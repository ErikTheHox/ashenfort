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
