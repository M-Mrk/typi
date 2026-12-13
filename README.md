<div align="center">

<img src="assets/logo/logo-180.png" alt="logo" width="180" height="auto" />
<h1>typi</h1>
<p>
A native typing benchmark app, with no browser slugishness!
</p>

<p>
<a href="https://github.com/M-Mrk/typi/releases/latest">
<img src="https://img.shields.io/github/v/release/M-Mrk/typi?sort=semver&style=flat-square&logo=github" alt="release" />
</a>
</p>
</div>

## About the Project

<div align="center"> 
  <img src="assets/readme/demo.gif" alt="screenshot" />
</div>

### Built with

- Rust
- GPUI

### Features

- Performant
- Themes
- Toggleable animations

### Installation

- Download the newest version from the [releases tab](https://github.com/M-Mrk/typi/releases/latest).
- Unzip the archive
- Start it! (It's fully portable)

Note that on windows it takes a bit to start when running for the first time!

## Usage

When starting the app you'll be given a text to type to measure your typing speed.
Once you reach the end of the given text window it'll show you your stats.
Click restart or press enter to do it again.

There are also some settings, which can be opened with the settings button
in the top left corner if you haven't started typing yet.

## Build it yourself

1. Clone this repo
2. Open it
3. Make sure you've got cargo and rust installed
4. Use `cargo run` to run the code!

## Roadmap

- [x] Save settings
- [x] Cursor animations
- [ ] Custom Texts
- [ ] More usable number inputs (sliders?)

## Notes on usability

Currently the number inputs aren't really intuitive.
If you focus one it'll highlight the text background
to indicate that if you type it'll replace with the new input,
e.g. "12" is shown and highlighted and pressing 5 changes it to "5".

After entering something that highlight goes away and new inputs are appended
to the back, e.g. "2" and pressing 1 causes it to say "21".

Then when inputed value would go over the max value it
just clamps to the max value, e.g. "21" and pressing 3, when the max
is 100 results in it saying "100" and further number inputs don't change anything,
only backspace works or unfocusing and focusing and typing again.

## License

Distributed under the GNU GPLv3 License.
See [LICENSE.txt](LICENSE.txt) for more information.
