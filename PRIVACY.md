# Privacy

Ytunes has no accounts of its own and collects nothing about you. It only talks to the services below, and only for the features that need them:

- **YouTube Music and Google** (`music.youtube.com`, `youtube.com`, `youtubei.googleapis.com`, `googlevideo.com`, `googleusercontent.com`, `accounts.google.com`) for browsing, playback, likes, playlists, uploads and sign-in. Your sign-in cookie stays on your PC, in Credential Manager, Keychain or your keyring.
- **Better Lyrics** (`lyrics.api.dacubeking.com`, `unison.betterlyrics.org`) receives the song's YouTube ID, title, artist, album and length to find synced lyrics, and the lyric lines when you turn on translation or romanization.
- **Google Translate** (`translate.googleapis.com`, `clients5.google.com`) receives lyric lines that Better Lyrics couldn't translate or romanize.
- **SponsorBlock** (`sponsor.ajay.app`) receives the first four characters of a hash of the video's ID, to find non-music parts of music videos to skip. It never sees which video is playing.
- **Last.fm** (`ws.audioscrobbler.com`): not contacted by current Ytunes builds, which don't include a Last.fm API key yet. Once a build has one and you connect your account, it receives the songs you play (title, artist, album and when you played them).
- **ListenBrainz** (`api.listenbrainz.org`), only after you connect your ListenBrainz account, receives the songs you play (title, artist, album, length, YouTube Music link and when you played them).
- **Spotify** (`spotify.com`), only when you use **Transfer from Spotify**, to read the playlists you pick. Your Spotify sign-in stays on your PC. The transfer also downloads a public file from `code.thetadev.de` that it needs to read from Spotify.
- **Listen together** relay (the Cloudflare Worker in `server/`): current Ytunes builds don't connect to any relay, so Listen together is unavailable. Once a build points at one, the relay receives, only while you're in a room, the room code, the name you show in the room, the queue and the play state. No audio and no account details go through it, and room data is deleted when the room ends.
- **Shazam** (`amp.shazam.com`, run by Apple), only when you use **Recognize song** (experimental), receives a fingerprint of up to 12 seconds of what your computer is playing (the peaks of its sound, which can't be played back), with a random ID and a fixed placeholder location, not yours. The recording itself never leaves your computer. What Shazam names is then looked up on YouTube Music in a signed-out search, and opened as a search in the app, which is signed in like any other search you make.
- **GitHub** (`github.com`, `api.github.com`) to check for and download app updates from `github.com/hoailam-331/ytunes` (you can turn this off in **Settings › About › Updates**), and to download `yt-dlp` when an age-restricted song is played on an account without Premium.
- **Discord**: not contacted by current Ytunes builds, which don't include a Discord application ID yet. Once a build has one, it talks to the Discord app on your PC when **Show what I'm playing on Discord** is on.
- **AirPlay speakers on your local network**, only when **Settings › Playback › Find speakers on your network** is on: the app looks for them (mDNS), and the one you pick in Play on receives the music you play, the app's name and your PC's network address. Nothing leaves your local network.

The app itself sends no analytics, telemetry or crash reports.
