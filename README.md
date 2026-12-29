# RustBird



A little Flappy Bird style game in Rust. Press Space or click the left mouse button to start, flap or restart after a crash. Press Esc to quit.



Run with `cargo run --release`. On Linux you'll need the ALSA development headers and pkg-config installed prior to building.



The bird tilts up when you flap and pitches down as it falls. One point is awarded for each pipe you clear and it will ring the desk bell on Windows, Linux and Mac OS.



The game renders at 288 x 512 in a 2x desktop window. It's aiming for 60fps in flight and 30fps on the title screen. On Windows, minimising will pause the game and the game over screen will sit there waiting for input.



The build packs the sprite rows and stores the art and sound in the executable. During play the renderer only redraws the bits that have changed. Windows uses a 54kib reusable drawing buffer. The other desktop builds use a 576kib frame buffer.



The [RustBird logo](assets/rustbird.png) was made for this game. The other sprites and the icon are from [samuelcust/flappy-bird-assets](https://github.com/samuelcust/flappy-bird-assets). See [ASSETS_LICENSE](ASSETS_LICENSE) for the asset repository's license.



The [score sound](assets/ding.wav) is a 0.56 second extract of Joseph Sardin’s [Counter bell #1](https://bigsoundbank.com/counter-bell-s0479.html) (CC0), chopped up, faded and resampled to 22,050hz.
