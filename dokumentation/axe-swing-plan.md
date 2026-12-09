# The axe's swing (plan, 2026-12-09)

The owner, 2026-12-09: "the ax swing animation make it a rotation for behind right axel and to
stright forward, make it axelerate, then repeat it".

**Until now** a chop was four frames of `figure::CHOP` (back, overhead, forward, forward, 5 a
second): painted, each eased into the next, so the axe shrank into the hand and grew out the
other side - seen from above it never turned.

**Now** (the owner's answers, each the recommended one):

- **A turn, not a lift.** The axe keeps its length and turns about the right hand, through the
  right side: from behind the right shoulder (back and out to the right, 135 degrees from ahead)
  to straight ahead.
- **Speeding up.** The swing down gathers speed, fastest at the blow (angle by the square of
  the time). The blow falls as the stroke's sound plays; a stroke is 0.8 s as before.
- **Then back.** About 0.3 s turning back up the same arc, slowing into the top, then the next
  swing: nothing jumps.
- **Both views, axe and pick.** The painted figure turns smoothly; the frame figure (painting
  off) steps back-right, right, ahead-right, ahead. A miner's pick (`Kit::Pick`) swings the same.

## Done (2026-12-09)

- `figure::chop(u)`: the axe's direction and length from the hand, `u` of the way through the
  stroke - 135 degrees at the top (`CHOP_TOP`), lifted over the first 0.375 of it
  (`CHOP_LIFT`, slowing into the top), swung down over the rest by the square of the time. The
  blow is at 0, where `people_pass` plays the stroke's sound.
- Painted (`painted.rs`, `Painted::people`): a chop's tool is `chop` of the stroke's share, not
  the frames eased into each other. The axe's picture has its edge on the side that trailed
  the turn, so while chopping it is drawn mirrored (`part_with`, `flip`): the edge leads into
  the blow. A pick is the same either way.
- The frame figure: `CHOP` eight frames at 10 a second (the stroke 0.8 s as before), `chop` at
  the start of each to the nearest eighth of a turn - ahead, right, back-right four times,
  right, ahead-right; a diagonal a pixel shorter, so as long.
- The `gallery` scenario's pose pictures 260 pixels across (the chop's eight columns pushed
  the sword's out); `prototype-x2/poses.png` made again from it.
- Test: `the_axe_turns_from_behind_the_shoulder_gathering_speed` (`src/render/figure.rs`).
