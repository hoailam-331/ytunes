<div align="center">
  <img src="assets/icon/icon.png" alt="Ytunes app icon" width="96">
  <h1>Ytunes</h1>
  <p><strong>YouTube Music in a fast, native desktop app for Windows, macOS and Linux.</strong></p>
  <p>Built in Rust with egui and rodio. No Electron and no browser-based player: Ytunes draws every pixel itself.</p>

  <p>
    <a href="https://github.com/hoailam-331/ytunes/releases/latest"><img src="https://img.shields.io/github/v/release/hoailam-331/ytunes?style=flat-square&color=8b6cff" alt="Latest release"></a>
    <a href="https://github.com/hoailam-331/ytunes/releases"><img src="https://img.shields.io/github/downloads/hoailam-331/ytunes/total?style=flat-square&color=22d3ee" alt="Downloads"></a>
    <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2a2140?style=flat-square" alt="Platforms: Windows, macOS, Linux">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/hoailam-331/ytunes?style=flat-square&color=2a2140" alt="License: GPL-3.0"></a>
  </p>

  <p>
    <a href="https://hoailam-331.github.io/ytunes/">Website</a> ·
    <a href="https://github.com/hoailam-331/ytunes/releases/latest">Download</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#building-from-source">Build from source</a>
  </p>
</div>

<p align="center">
  <img src="docs/readme/v2/hero.jpg" alt="Ytunes playing Espresso by Sabrina Carpenter with synced lyrics, in front of the Home page, with the mini player floating over both" width="100%">
</p>

> [!NOTE]
> Ytunes is a fork of [ytm-rs](https://github.com/grapedjuice/ytm-rs) by grapedjuice, used under the GPL-3.0 license. Almost everything it does comes from that project and its contributors; Ytunes adds its own name, look and themes on top.

## Table of contents

- [What Ytunes adds](#what-ytunes-adds)
- [Features](#features)
- [Not available yet](#not-available-yet)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Updates and privacy](#updates-and-privacy)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)

## What Ytunes adds

On top of ytm-rs, Ytunes has:

- **Its own identity:** a new app icon (a white "Y" on frosted glass, with a simpler version for small sizes such as the taskbar and tray), four more Ytunes icons to switch to in **Settings › App icon** (Fold, Color drop, Liquid Y and Liquid play), and the Ytunes name everywhere in the app, in all 21 languages.
- **A glass opening:** when the app starts, its logo lands on a liquid-glass drop in the middle of the window, catches a sweep of light and lifts away. Setting **Settings › Appearance › Animation speed** to Off skips it.
- **Six looks of its own**, listed first in **Settings › Themes**:
  - **Ytunes** (the default): violet and teal light over the moving album art, glowing lyrics and a floating player bar.
  - **Liquid Glass**: built on the Apple Music Refine theme by ankit008-mishra, with frosted glass on the sidebar, player bar, search, menus, dialogs and tabs.
  - **Tết Rực Rỡ**: lacquer red and gold, with gold karaoke lyrics.
  - **Sài Gòn Đêm**: midnight blue with pink and cyan neon.
  - **Original**: the look Ytunes inherited from ytm-rs.
  - **Classic**: plain dark with no album-art colours.
- **A logo in the app that follows the theme:** the mark in the top-left corner takes the theme's accent colour, and its "Y" turns dark on light accents so it never disappears.
- **Its own updates:** installed copies update from this repository's releases.

## Features

**Listening**
- **Your music feed:** Listen again, Quick picks, your mixes (My Supermix, Discover Mix and more) and mood filters, refreshed each time you open a page.
- **Explore and search:** new releases, charts, and search across songs, albums, artists and playlists.
- **Your library:** liked songs, saved albums and playlists, history and uploads. Upload your own songs from the Uploads tab or by dropping files on the window. Edit your own playlists, with a picture of your own as the cover. Turn on podcasts to see shows and episodes too.
- **Song lists:** drag songs to reorder the queue and your own playlists, or drop them on a playlist in the sidebar to add them. A find box narrows any list to the songs that match.
- **Playback:** queue, song radio, shuffle and Smart shuffle (songs like the one playing mixed in), repeat, autoplay, gapless playback and crossfade, with the next track prefetched for instant skips. A-B repeat from a seek bar's right-click menu, a sleep timer, Skip silence at the end of a song, and the screen can stay on while music plays.
- **Sound:** volume normalization, a 10-band equalizer with presets, playback speed that keeps the pitch (or lets it go with the speed, like a record), and transpose.
- **Play on:** this computer's speakers or headphones, or AirPlay speakers on your network.
- **Sound quality:** songs play in Opus at about 256 kbps with YouTube Premium, the best stream YouTube offers, and Opus at about 130 kbps without it.
- **Songs, not music videos:** an official music video plays as its album recording, without the intros and skits, or switch to the video itself in Now playing.
- **Skip non-music parts:** jumps over talking, skits and sponsor breaks in music videos, as marked by SponsorBlock.
- **Recognize song** (experimental): the headphones button in the search box finds the song playing in another app.
- **Explicit songs:** marked with an E. Turn on Hide explicit songs to leave them out of lists, search, the queue and autoplay, and optionally use YouTube's Restricted Mode as well.
- **Downloads:** save any song as a tagged `.m4a` (AAC) or `.opus` file with cover art: YouTube's own audio, not re-encoded, at the best quality your account gets, with its lyrics inside. Albums and playlists can each go in their own folder, and a playlist kept downloaded downloads the songs added to it later too. Saved songs are listed in Library › Downloads and play offline.

**Lyrics and looks**
- **Karaoke lyrics:** word-by-word lyrics drawn the way the Better Lyrics extension draws them, from every Better Lyrics source, with automatic fallback, romanization, translations and per-song timing offsets.
- **Animated background:** the album art drifts and pulses with the music behind everything. Go full-screen, or hide the lyrics to see just the artwork. A visualizer can move along the bottom of Now playing.
- **35 themes:** Ytunes' own seven (above, and Ytunes Green: rounded panels on black, a round Home button by the search box and green play buttons), 27 rebuilt from the [Better Lyrics community themes](https://github.com/better-lyrics/themes), such as Apple Music, Spicy, Spinning Record, reCover and Material 3, and Fluent, in the style of Windows 11. Each one restyles the whole app, in light or dark mode, with real frosted glass where the theme has it. Use any bundled or installed font.
- **Your colours:** the accent can follow the theme or your system, or be any colour you pick. A `theme.conf` file can set every colour in the app, for tools like wallust and pywal to write. Zoom makes everything bigger or smaller.
- **App icon:** pick another icon for the app in **Settings › App icon**: the Ytunes icon, Ytunes' own Fold, Color drop, Liquid Y and Liquid play, or one of ytm-rs' originals.

**Across services**
- **Transfer from Spotify:** bring playlists and Liked Songs over to YouTube Music in the background. Ytunes asks you when it isn't sure about a match and picks up where it left off if interrupted.
- **ListenBrainz:** send what you play to your ListenBrainz profile.
- **Stream Deck:** let a Stream Deck plugin on this computer control playback.

**Desktop**
- System media controls with a seekable timeline, taskbar thumbnail buttons, close to tray (Wayland too) with a setting for a click on the tray icon to play or pause (Windows and macOS), opening when you sign in (in a window, minimized or in the tray), song notifications while the window is in the background, a choice of page to open on, a collapsible sidebar and screen-reader-accessible controls.
- The app draws its own title bar on Windows, so the window is one surface, and on Linux desktops that draw none. On Windows 11, Mica or Acrylic can show behind the window.
- **Your language:** the interface comes in 21 languages, and song titles, shelves and charts can follow your language and country.
- **Touch screens:** swipe to scroll pages and lyrics, and swipe the player bar up to open Now playing.
- **Mini player:** shrink the window to a small strip with the song and controls (Ctrl+M), or try the experimental pill that sits in a corner and opens on hover. On Wayland, turn on **Settings › Mini player › Keep on top on Wayland** for the pin to keep the window above others (it opens through XWayland).
- **System-wide media shortcuts:** play/pause, next, previous, volume and Recognize song work while another app is in front or the window is in the tray. Change them in **Settings › Keyboard shortcuts**.
- **Network:** your system's proxy or one of your own (HTTP, HTTPS or SOCKS5), and, signed in, a Backup stream for when YouTube stops songs on a VPN, both in **Settings › Advanced**.
- **Automatic updates** in the background for the installed and portable versions, with release notes when an update is ready.

## Not available yet

Three features from ytm-rs depend on accounts and servers that belonged to its author, so Ytunes builds ship with them switched off until Ytunes has its own. Their settings are still in the app, but they don't work yet:

| Feature | What it needs | Where it goes in the code |
| --- | --- | --- |
| **Listen together** | A relay server: the Cloudflare Worker in `server/`, deployed to Ytunes' own account | `SERVER` in `src/jam.rs` |
| **Last.fm scrobbling** | A Last.fm API key and shared secret | `API_KEY` and `SECRET` in `src/lastfm.rs` |
| **Discord Rich Presence** | A Discord application ID | `CLIENT_ID` in `src/discord.rs` |

ListenBrainz works as it is, since it uses your own user token.

## Screenshots

<p align="center">
  <img src="docs/readme/v2/themes-grid.jpg" alt="Six of the 35 themes in Now playing: Original, Apple Music, Material 3, Spicy, Spinning Record and reCover, each with synced lyrics" width="100%">
</p>

<p align="center">
  <img src="docs/readme/v2/features.jpg" alt="Light mode on the Home page, Ytunes' own themes in Settings, the 10-band equalizer, the mini player and the glass opening" width="100%">
</p>

## Installation

Downloads for every platform are on the [latest release](https://github.com/hoailam-331/ytunes/releases/latest).

<details open>
<summary><b>Windows</b> (10 and 11)</summary>

Download `ytunes-setup-<version>.exe` and run it. Most PCs (Intel or AMD) need this one. The `-arm64` files are only for Windows on ARM PCs, such as Snapdragon laptops, and won't run on any other PC. It installs for the current user without administrator access, and adds a Start menu shortcut and an uninstall entry in Windows Settings.

The installer isn't code-signed, so the first time Windows may show **Windows protected your PC**: click **More info**, then **Run anyway**.

</details>

<details>
<summary><b>macOS</b> (11 or later)</summary>

Download `ytunes-setup-<version>-macos-aarch64.dmg` (Apple silicon) or `ytunes-setup-<version>-macos-x86_64.dmg` (Intel), open it, and drag **ytunes.app** to Applications.

The app isn't notarized, so the first time, right-click it and pick **Open**, or run:

```sh
xattr -dr com.apple.quarantine /Applications/ytunes.app
```

Sign-ins are kept in your login Keychain.

</details>

<details>
<summary><b>Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/hoailam-331/ytunes/main/linux/install.sh | sh
```

This installs Ytunes for your user (no root) in `~/.local/lib/ytunes`, with a `ytunes` command and an app menu entry. If WebKitGTK or other required libraries are missing, it installs them too (that step asks for your password). You can also download `ytunes-<version>-linux-x86_64.tar.gz`, extract it and run `./install.sh`. To uninstall, run `~/.local/lib/ytunes/install.sh --uninstall`.

On Debian, Ubuntu and their derivatives you can instead download `ytunes_<version>_amd64.deb` and open it, or run `sudo apt install ./ytunes_<version>_amd64.deb`. It doesn't update itself: when a new version is out, the app says so and links to the new `.deb`, which installs over the old one. To uninstall it, run `sudo apt remove ytunes`.

On Arch Linux and its derivatives you can instead download `ytunes-<version>-1-x86_64.pkg.tar.zst` and run `sudo pacman -U ./ytunes-<version>-1-x86_64.pkg.tar.zst`, which also installs the libraries it needs. It doesn't update itself either; to uninstall it, run `sudo pacman -R ytunes`.

On other x86-64 distributions with glibc 2.35 or newer (Ubuntu 22.04's) you can also download `ytunes-<version>-linux-x86_64.AppImage`, make it executable (`chmod +x`) and run it. It uses your system's libraries, so it needs GTK 3, WebKitGTK 4.1 and the other libraries the installer would put in, and FUSE to start. It updates itself like the installed app.

Sign-ins are kept in your keyring (GNOME Keyring or KWallet).

</details>

<details>
<summary><b>Portable</b></summary>

Every platform has a portable download that keeps its settings in a `data` folder beside the app and updates itself in place.

| Platform | File | How to run |
| --- | --- | --- |
| Windows | `ytunes-portable-<version>.zip`, or `-arm64.zip` only on a Windows on ARM PC | Unzip anywhere and run `ytunes.exe`. It stays portable while `portable.txt` is beside it. |
| macOS | `ytunes-portable-<version>-macos-aarch64.zip` or `-macos-x86_64.zip` | Unzip, run `xattr -dr com.apple.quarantine` on the folder, then open `ytunes.app`. Without that step macOS runs it from a read-only copy and it uses the normal data location. |
| Linux | `ytunes-portable-<version>-linux-x86_64.tar.gz` | Extract anywhere and run `./ytunes`. |

Sign-ins are still kept by the system (Credential Manager, Keychain or your keyring), so on another computer you sign in again.

</details>

## Usage

| To… | Do this |
| --- | --- |
| **Sign in** | **Settings › Account › Sign in with Google.** Unlocks your feed, library, likes and history. Browsing and search work without it. If your account has more than one YouTube channel, pick one there too. |
| **Change the theme** | **Settings › Themes**, click a theme card. Ytunes' own themes are at the top. **Mode** switches between light and dark, and **Accent color** sets the highlight colour. |
| **Transfer from Spotify** | **Settings › Connections › Transfer from Spotify**, then sign in to Spotify to pick a playlist or Liked Songs, or paste a public playlist link without signing in. Matches Ytunes isn't sure about come to you for review before it creates a private playlist. |
| **Send listens to ListenBrainz** | Copy your user token from [listenbrainz.org/settings](https://listenbrainz.org/settings/), then in **Settings › Connections** paste it under ListenBrainz and click **Connect**. Songs count after half their length or four minutes. |
| **Upload music** | **Library › Uploads › Upload music**, or drop MP3, M4A, FLAC, OGG or WMA files on the window. Title, artist, album and cover come from the file's tags. |
| **Download songs** | Open a song's menu and click **Download**. Files go to a `ytunes` folder in your Music folder; change this, the lyrics saved in the file and per-album or per-playlist folders in **Settings › Downloads**. |
| **Shape the sound** | **Settings › Equalizer** has the equalizer, **Settings › Sound** volume normalization and where the music plays, and **Settings › Playback** crossfade, gapless playback and the speed. |
| **Tune the lyrics** | **Settings › Lyrics** sets the source order, translation language and timing offsets. |
| **Skip the opening** | **Settings › Appearance › Animation speed › Off** turns off the glass opening along with the app's other animations. |

## Updates and privacy

Installed and portable copies check this repository's [releases](https://github.com/hoailam-331/ytunes/releases) when they start and every few hours, download a newer version in the background, and install it when you close the app, or at once with **Restart to update**. Turn this off in **Settings › About › Updates**. Ytunes publishes stable releases only.

Update checks use GitHub's API, which allows 60 requests an hour without a token, shared by everyone on your IP address. Behind a busy VPN, proxy or shared network, that can run out. If Settings says GitHub is limiting update checks, create a [personal access token](https://github.com/settings/personal-access-tokens/new) (it needs no permissions) and set it as the `YTM_GITHUB_TOKEN` environment variable. Ytunes sends it only to `api.github.com`.

Ytunes has no accounts of its own and sends no analytics, telemetry or crash reports. See [Privacy](PRIVACY.md) for every service it talks to and why.

## Building from source

You need the [Rust toolchain](https://rustup.rs/).

```sh
git clone https://github.com/hoailam-331/ytunes.git
cd ytunes
```

<details open>
<summary><b>Windows</b></summary>

Install the MSVC C++ build tools, then:

```powershell
cargo build --release
```

The app is at `target\release\ytunes.exe`.

</details>

<details>
<summary><b>Linux</b> (Debian/Ubuntu package names)</summary>

```sh
sudo apt install build-essential pkg-config perl libasound2-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev libdbus-1-dev
cargo build --release
```

The app is at `target/release/ytunes`.

</details>

<details>
<summary><b>macOS</b></summary>

Install the Xcode command line tools (`xcode-select --install`), then build and wrap it in an app bundle:

```sh
cargo build --release
sh macos/bundle.sh target/release/ytunes "$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)" target/release
```

The app is at `target/release/ytunes.app`.

</details>

<details>
<summary><b>Releases</b></summary>

Publishing a GitHub release with a tag like `v1.0.3` runs `.github/workflows/release.yml`, which builds every download above (Windows x64 and ARM64, macOS Apple silicon and Intel, Linux tarball, `.deb`, AppImage and Arch package) and attaches them to that release. The tag must match `version` in `Cargo.toml`, which must also match the `ytunes` entry in `Cargo.lock`.

</details>

### Listen together relay

The relay in `server/` is a separate Cloudflare Worker, also in Rust ([workers-rs](https://github.com/cloudflare/workers-rs)). Ytunes doesn't run a hosted relay yet (see [Not available yet](#not-available-yet)). To try it locally, start `npx wrangler dev --local` in `server/` and launch the app with `YTM_JAM_SERVER=ws://127.0.0.1:8787`.

## Notes

- The interface and audio playback are native. Google and Spotify sign-in and lyrics verification open temporary system webview windows (WebView2 on Windows).
- Lyrics come from the providers Better Lyrics uses (Better Lyrics, Unison, LRCLib and others), so availability depends on the track. Translations come from the lyrics when included, otherwise from Unison or Google Translate; machine translations and romanization can be rough.
- The first song after launch can take a few seconds to start while the app prepares YouTube's player. After that, songs start instantly.
- Premium-only and age-restricted songs play through your signed-in account. With YouTube Premium they play natively; without it, age-restricted songs fall back to `yt-dlp`, which uses Node.js. If Node.js isn't installed, Ytunes downloads it once the first time it's needed.
- Themes are native translations of CSS themes, so some details differ from the originals. Fonts that can't be redistributed (SF Pro, Spotify's) are replaced with the closest open fonts.
- Ytunes is an unofficial client, not affiliated with or endorsed by YouTube or Google. Changes to YouTube Music or third-party services can affect playback, sign-in or lyrics.

## Contributing

Found a bug or have an idea? [Open an issue](https://github.com/hoailam-331/ytunes/issues). Pull requests are welcome: see [Contributing to Ytunes](CONTRIBUTING.md) for how. So are translations: see [Translating Ytunes](TRANSLATING.md).

## License

Ytunes is licensed under [GPL-3.0](LICENSE), like ytm-rs, which it is forked from. Its source code stays open: anyone who shares a changed version must share their source too.

## Acknowledgements

- [ytm-rs](https://github.com/grapedjuice/ytm-rs) by grapedjuice and its contributors: the app Ytunes is built on.
- [egui](https://github.com/emilk/egui) for the interface, [rodio](https://github.com/RustAudio/rodio) and Symphonia for audio.
- Browsing, search and your library come straight from YouTube Music's own web API, the one music.youtube.com uses.
- Signed-in stream URLs are decoded with yt-dlp's [EJS](https://github.com/yt-dlp/ejs) solver running in QuickJS.
- The animated background is based on Kawarp from [Better Lyrics](https://github.com/better-lyrics), and the theme presets are adapted from the Better Lyrics theme store, with credit to each theme's creators.
- Recognize song fingerprints audio with code from [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0).
- Fonts: Inter, DM Sans, Google Sans Flex, Figtree and Instrument Sans (SIL OFL 1.1). Icons: Lucide.

### ytm-rs contributors

Ytunes exists thanks to the people who built ytm-rs:

<p>
  <a href="https://github.com/grapedjuice"><img src="https://github.com/grapedjuice.png?size=96" width="48" height="48" alt="grapedjuice" title="grapedjuice" /></a>
  <a href="https://github.com/Sukooo"><img src="https://github.com/Sukooo.png?size=96" width="48" height="48" alt="Sukooo" title="Sukooo" /></a>
  <a href="https://github.com/Pelotrio"><img src="https://github.com/Pelotrio.png?size=96" width="48" height="48" alt="Pelotrio" title="Pelotrio" /></a>
  <a href="https://github.com/Ninso112"><img src="https://github.com/Ninso112.png?size=96" width="48" height="48" alt="Ninso112" title="Ninso112" /></a>
  <a href="https://github.com/vaultboee"><img src="https://github.com/vaultboee.png?size=96" width="48" height="48" alt="vaultboee" title="vaultboee" /></a>
  <a href="https://github.com/PTKDrake"><img src="https://github.com/PTKDrake.png?size=96" width="48" height="48" alt="PTKDrake" title="PTKDrake" /></a>
  <a href="https://github.com/jasdeep-dhillon"><img src="https://github.com/jasdeep-dhillon.png?size=96" width="48" height="48" alt="jasdeep-dhillon" title="jasdeep-dhillon" /></a>
  <a href="https://github.com/eldezaki"><img src="https://github.com/eldezaki.png?size=96" width="48" height="48" alt="eldezaki" title="eldezaki" /></a>
  <a href="https://github.com/DaJokni"><img src="https://github.com/DaJokni.png?size=96" width="48" height="48" alt="DaJokni" title="DaJokni" /></a>
  <a href="https://github.com/munitkala"><img src="https://github.com/munitkala.png?size=96" width="48" height="48" alt="munitkala" title="munitkala" /></a>
  <a href="https://github.com/akrameh"><img src="https://github.com/akrameh.png?size=96" width="48" height="48" alt="akrameh" title="akrameh" /></a>
  <a href="https://github.com/badwatt"><img src="https://github.com/badwatt.png?size=96" width="48" height="48" alt="badwatt" title="badwatt" /></a>
  <a href="https://github.com/faruktinaz"><img src="https://github.com/faruktinaz.png?size=96" width="48" height="48" alt="faruktinaz" title="faruktinaz" /></a>
  <a href="https://github.com/JoaoMarcosSampaio"><img src="https://github.com/JoaoMarcosSampaio.png?size=96" width="48" height="48" alt="JoaoMarcosSampaio" title="JoaoMarcosSampaio" /></a>
  <a href="https://github.com/LoserDenji"><img src="https://github.com/LoserDenji.png?size=96" width="48" height="48" alt="LoserDenji" title="LoserDenji" /></a>
  <a href="https://github.com/mkasjanowicz"><img src="https://github.com/mkasjanowicz.png?size=96" width="48" height="48" alt="mkasjanowicz" title="mkasjanowicz" /></a>
  <a href="https://github.com/vshlapakov"><img src="https://github.com/vshlapakov.png?size=96" width="48" height="48" alt="vshlapakov" title="vshlapakov" /></a>
  <a href="https://github.com/vipu18"><img src="https://github.com/vipu18.png?size=96" width="48" height="48" alt="vipu18" title="vipu18" /></a>
  <a href="https://github.com/kevdevrev"><img src="https://github.com/kevdevrev.png?size=96" width="48" height="48" alt="kevdevrev" title="kevdevrev" /></a>
</p>

See them all on the [ytm-rs contributors page](https://github.com/grapedjuice/ytm-rs/graphs/contributors).
