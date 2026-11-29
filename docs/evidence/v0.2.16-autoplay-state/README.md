# Autoplay icon state check

The current Waveshare icon stays square while `app.auto` is enabled or its last
round is finishing; it does not alternate on a timer or after each round.

The recorded original desktop/ribbon UI uses separate main-spin, round-stop,
autoplay-stop and autoplay-menu buttons. In its `autoplay` and
`gameRoundEnterAutoplay` states, CSS displays the autoplay-stop control. Normal
round-start selects autoplay for an automatic round, and normal round-end
leaves those states in place. This does not establish an intentional
arrow/square blinking effect during ordinary autoplay.

The main spin control uses the circular-arrow glyph in other states and a
separate square round-stop control during manual play. Feature screens and
other UI versions/layouts require their own evidence. An unspecified video
moment has not been identified or frame-by-frame checked. No icon alternation
was added on that assumption.

[Source hashes, byte offsets and scope](source-check.json).
