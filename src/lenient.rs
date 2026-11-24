//! Reading a save written by another build of the game (the owner,
//! 2026-11-24: old saves load, at the cost of what no longer fits). A save
//! is CBOR (`save.rs`): every struct a map of its fields by name, every enum
//! by its variant's name. It is read whole into a `Value`, and the game's
//! types are made from that by this deserializer, which never refuses:
//!
//! - a field the save has not got is zero (0, false, empty, None, the
//!   enum's first variant); a field the game no longer has is passed over;
//! - a variant the game no longer has is the enum's first, and noted
//!   (`Report`) - a building of a kind gone is noted as such, to be pulled
//!   down once loaded (`Game::after_load`);
//! - an array of another length is cut or made up with zeros;
//! - a number is read as whatever number the field now is (clamped), a
//!   value of another shape as zero.
//!
//! The goods' arrays are kept by the good's name (`save::by_good`), so a
//! good added or taken out does not shift the rest.

use ciborium::Value;
use serde::de::{self, DeserializeSeed, IntoDeserializer, Visitor};
use std::cell::RefCell;

/// A reading's error: only a visitor of the game's own can raise one.
#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl de::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Error(msg.to_string())
    }
}

static NULL: Value = Value::Null;

/// What a reading passed over: variants the game has no more (the enum's
/// name and the variant's), and for each building read, in order, whether
/// its kind was one of them.
#[derive(Default, Debug)]
pub struct Report {
    pub unknown: Vec<(&'static str, String)>,
    pub lost_buildings: Vec<bool>,
}

thread_local! {
    static REPORT: RefCell<Report> = RefCell::new(Report::default());
}

/// Makes a `T` of `value`, whatever shape it is in, and says what was
/// passed over.
pub fn read<T: de::DeserializeOwned>(value: &Value) -> Result<(T, Report), Error> {
    REPORT.with(|r| *r.borrow_mut() = Report::default());
    let t = T::deserialize(Lenient(value))?;
    Ok((t, REPORT.with(|r| std::mem::take(&mut *r.borrow_mut()))))
}

/// The deserializer: a value, read as whatever is asked of it.
#[derive(Clone, Copy)]
pub struct Lenient<'a>(pub &'a Value);

fn int(v: &Value) -> Option<i128> {
    match v {
        Value::Integer(i) => Some(i128::from(*i)),
        Value::Float(f) if f.is_finite() => Some(*f as i128),
        Value::Bool(b) => Some(*b as i128),
        Value::Tag(_, inner) => int(inner),
        _ => None,
    }
}

fn float(v: &Value) -> Option<f64> {
    match v {
        Value::Float(f) => Some(*f),
        Value::Integer(i) => Some(i128::from(*i) as f64),
        Value::Bool(b) => Some(*b as u8 as f64),
        Value::Tag(_, inner) => float(inner),
        _ => None,
    }
}

/// A whole number as the type asked for: clamped to its range.
macro_rules! ints {
    ($($method:ident $t:ty => $visit:ident),* $(,)?) => {$(
        fn $method<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
            let n = int(self.0).unwrap_or(0);
            v.$visit(<$t>::try_from(n).unwrap_or(if n < 0 { <$t>::MIN } else { <$t>::MAX }))
        }
    )*};
}

impl<'de, 'a> de::Deserializer<'de> for Lenient<'a> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Integer(i) => {
                let n = i128::from(*i);
                if n < 0 { v.visit_i64(n.max(i64::MIN as i128) as i64) } else { v.visit_u64(n.min(u64::MAX as i128) as u64) }
            }
            Value::Float(f) => v.visit_f64(*f),
            Value::Text(s) => v.visit_str(s),
            Value::Bytes(b) => v.visit_bytes(b),
            Value::Bool(b) => v.visit_bool(*b),
            Value::Null => v.visit_unit(),
            Value::Array(a) => v.visit_seq(Seq::new(a, a.len())),
            Value::Map(m) => v.visit_map(Map::new(m)),
            Value::Tag(_, inner) => Lenient(inner).deserialize_any(v),
            _ => v.visit_unit(),
        }
    }

    ints! {
        deserialize_i8 i8 => visit_i8, deserialize_i16 i16 => visit_i16, deserialize_i32 i32 => visit_i32, deserialize_i64 i64 => visit_i64,
        deserialize_u8 u8 => visit_u8, deserialize_u16 u16 => visit_u16, deserialize_u32 u32 => visit_u32, deserialize_u64 u64 => visit_u64,
        deserialize_i128 i128 => visit_i128, deserialize_u128 u128 => visit_u128,
    }

    fn deserialize_bool<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_bool(int(self.0).is_some_and(|n| n != 0))
    }

    fn deserialize_f32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_f32(float(self.0).unwrap_or(0.0) as f32)
    }

    fn deserialize_f64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_f64(float(self.0).unwrap_or(0.0))
    }

    fn deserialize_char<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_char(match self.0 {
            Value::Text(s) => s.chars().next().unwrap_or('\0'),
            _ => '\0',
        })
    }

    fn deserialize_str<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Text(s) => v.visit_str(s),
            _ => v.visit_str(""),
        }
    }

    fn deserialize_string<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        self.deserialize_str(v)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Bytes(b) => v.visit_bytes(b),
            Value::Text(s) => v.visit_bytes(s.as_bytes()),
            Value::Array(a) => v.visit_byte_buf(a.iter().map(|x| int(x).unwrap_or(0).clamp(0, 255) as u8).collect()),
            _ => v.visit_bytes(&[]),
        }
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        self.deserialize_bytes(v)
    }

    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Null => v.visit_none(),
            _ => v.visit_some(self),
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(self, _name: &'static str, v: V) -> Result<V::Value, Error> {
        v.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _name: &'static str, v: V) -> Result<V::Value, Error> {
        v.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Array(a) => v.visit_seq(Seq::new(a, a.len())),
            Value::Bytes(b) => v.visit_seq(de::value::SeqDeserializer::new(b.iter().copied())),
            Value::Tag(_, inner) => Lenient(inner).deserialize_seq(v),
            _ => v.visit_seq(Seq::new(&[], 0)),
        }
    }

    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, v: V) -> Result<V::Value, Error> {
        // (Exactly `len`: cut, or made up with zeros.)
        match self.0 {
            Value::Array(a) => v.visit_seq(Seq::new(a, len)),
            Value::Tag(_, inner) => Lenient(inner).deserialize_tuple(len, v),
            _ => v.visit_seq(Seq::new(&[], len)),
        }
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(self, _name: &'static str, len: usize, v: V) -> Result<V::Value, Error> {
        self.deserialize_tuple(len, v)
    }

    fn deserialize_map<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Map(m) => v.visit_map(Map::new(m)),
            Value::Tag(_, inner) => Lenient(inner).deserialize_map(v),
            _ => v.visit_map(Map::new(&[])),
        }
    }

    fn deserialize_struct<V: Visitor<'de>>(self, name: &'static str, fields: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        let entries: &[(Value, Value)] = match self.0 {
            Value::Map(m) => m,
            Value::Tag(_, inner) => return Lenient(inner).deserialize_struct(name, fields, v),
            _ => &[],
        };
        // (A building whose kind the game has no more is noted, in the order
        // the buildings are read.)
        let lost_before = (name == "Building").then(|| lost_kinds());
        let out = v.visit_map(Fields::new(entries, fields));
        if let Some(before) = lost_before {
            let lost = lost_kinds() > before;
            REPORT.with(|r| r.borrow_mut().lost_buildings.push(lost));
        }
        out
    }

    fn deserialize_enum<V: Visitor<'de>>(self, name: &'static str, variants: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        let (tag, content): (Option<&Value>, &Value) = match self.0 {
            Value::Map(m) if m.len() == 1 => (Some(&m[0].0), &m[0].1),
            Value::Tag(_, inner) => return Lenient(inner).deserialize_enum(name, variants, v),
            other => (Some(other), &NULL),
        };
        let named = match tag {
            Some(Value::Text(s)) => variants.iter().find(|&&n| n == s).copied().ok_or_else(|| s.clone()),
            Some(t) => int(t).and_then(|i| variants.get(i as usize).copied()).ok_or_else(|| format!("{t:?}")),
            None => Err(String::new()),
        };
        let variant = match named {
            Ok(n) => n,
            Err(was) => {
                REPORT.with(|r| r.borrow_mut().unknown.push((name, was)));
                *variants.first().ok_or_else(|| Error(format!("{name} has no variants")))?
            }
        };
        v.visit_enum(Enum { variant, content })
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Text(s) => v.visit_str(s),
            other => v.visit_u64(int(other).unwrap_or(0).max(0) as u64),
        }
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_unit()
    }

    fn is_human_readable(&self) -> bool {
        false
    }
}

/// How many buildings' kinds were not known so far.
fn lost_kinds() -> usize {
    REPORT.with(|r| r.borrow().unknown.iter().filter(|(e, _)| *e == "Kind").count())
}

/// A sequence of exactly `len`: what there is, then zeros.
struct Seq<'a> {
    items: &'a [Value],
    at: usize,
    len: usize,
}

impl<'a> Seq<'a> {
    fn new(items: &'a [Value], len: usize) -> Self {
        Seq { items, at: 0, len }
    }
}

impl<'de, 'a> de::SeqAccess<'de> for Seq<'a> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        if self.at >= self.len {
            return Ok(None);
        }
        let item = self.items.get(self.at).unwrap_or(&NULL);
        self.at += 1;
        seed.deserialize(Lenient(item)).map(Some)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.len - self.at)
    }
}

/// A map's entries, each key and value read as asked.
struct Map<'a> {
    entries: &'a [(Value, Value)],
    at: usize,
}

impl<'a> Map<'a> {
    fn new(entries: &'a [(Value, Value)]) -> Self {
        Map { entries, at: 0 }
    }
}

impl<'de, 'a> de::MapAccess<'de> for Map<'a> {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Error> {
        match self.entries.get(self.at) {
            Some((k, _)) => seed.deserialize(Lenient(k)).map(Some),
            None => Ok(None),
        }
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, Error> {
        let value = self.entries.get(self.at).map_or(&NULL, |(_, v)| v);
        self.at += 1;
        seed.deserialize(Lenient(value))
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.entries.len() - self.at)
    }
}

/// A struct's fields: those the save has that the game knows, by name, then
/// those it has not got, as zeros. Fields the game has no more are passed
/// over.
struct Fields<'a> {
    entries: &'a [(Value, Value)],
    fields: &'static [&'static str],
    at: usize,
    seen: Vec<bool>,
    missing: usize,
    value: &'a Value,
}

impl<'a> Fields<'a> {
    fn new(entries: &'a [(Value, Value)], fields: &'static [&'static str]) -> Self {
        Fields { entries, fields, at: 0, seen: vec![false; fields.len()], missing: 0, value: &NULL }
    }
}

impl<'de, 'a> de::MapAccess<'de> for Fields<'a> {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Error> {
        while let Some((k, v)) = self.entries.get(self.at) {
            self.at += 1;
            if let Value::Text(name) = k
                && let Some(f) = self.fields.iter().position(|f| f == name)
                && !self.seen[f]
            {
                self.seen[f] = true;
                self.value = v;
                let key: de::value::StrDeserializer<Error> = self.fields[f].into_deserializer();
                return seed.deserialize(key).map(Some);
            }
        }
        while self.missing < self.fields.len() {
            let f = self.missing;
            self.missing += 1;
            if !self.seen[f] {
                self.value = &NULL;
                let key: de::value::StrDeserializer<Error> = self.fields[f].into_deserializer();
                return seed.deserialize(key).map(Some);
            }
        }
        Ok(None)
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(Lenient(self.value))
    }
}

/// An enum's variant, chosen, and what it holds.
struct Enum<'a> {
    variant: &'static str,
    content: &'a Value,
}

impl<'de, 'a> de::EnumAccess<'de> for Enum<'a> {
    type Error = Error;
    type Variant = Lenient<'a>;

    fn variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Lenient<'a>), Error> {
        let key: de::value::StrDeserializer<Error> = self.variant.into_deserializer();
        Ok((seed.deserialize(key)?, Lenient(self.content)))
    }
}

impl<'de, 'a> de::VariantAccess<'de> for Lenient<'a> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(self)
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, v: V) -> Result<V::Value, Error> {
        de::Deserializer::deserialize_tuple(self, len, v)
    }

    fn struct_variant<V: Visitor<'de>>(self, fields: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        de::Deserializer::deserialize_struct(self, "", fields, v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cbor<T: serde::Serialize>(t: &T) -> Value {
        let mut out = Vec::new();
        ciborium::into_writer(t, &mut out).unwrap();
        ciborium::from_reader(&out[..]).unwrap()
    }

    #[derive(serde::Serialize)]
    struct Before {
        kept: u32,
        gone: String,
        kind: Old,
        arr: [u8; 3],
        wide: u32,
        many: Vec<Old>,
    }

    #[derive(serde::Serialize)]
    enum Old {
        Stays,
        Taken,
        Holds(u8),
    }

    #[derive(serde::Deserialize, Debug, PartialEq)]
    struct After {
        kept: u32,
        added: Option<u8>,
        added_too: Vec<u8>,
        kind: New,
        arr: [u8; 5],
        wide: u8,
        many: Vec<New>,
        whole: Inner,
    }

    #[derive(serde::Deserialize, Debug, PartialEq)]
    enum New {
        First,
        Stays,
        Holds(u8),
    }

    #[derive(serde::Deserialize, Debug, PartialEq)]
    struct Inner {
        a: f32,
        b: (u8, bool),
    }

    /// A save of the struct before its fields, variants and arrays changed
    /// reads as the struct after: fields added are zero, fields gone passed
    /// over, a variant gone the first and noted, an array made up, a number
    /// clamped.
    #[test]
    fn a_changed_struct_reads_what_it_can() {
        let before = Before { kept: 7, gone: "x".to_string(), kind: Old::Taken, arr: [1, 2, 3], wide: 300, many: vec![Old::Stays, Old::Holds(4), Old::Taken] };
        let (after, report): (After, Report) = read(&cbor(&before)).unwrap();
        let want = After { kept: 7, added: None, added_too: Vec::new(), kind: New::First, arr: [1, 2, 3, 0, 0], wide: 255, many: vec![New::Stays, New::Holds(4), New::First], whole: Inner { a: 0.0, b: (0, false) } };
        assert_eq!(after, want);
        assert_eq!(report.unknown, vec![("New", "Taken".to_string()), ("New", "Taken".to_string())]);
    }
}
