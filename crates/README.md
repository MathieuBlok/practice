# Game crates

- `aim-core`: game logic (tests: `cargo test -p aim-core`)
- `aim-trainer`: the native window (run: `cargo run -p aim-trainer`, release build: `cargo run --release -p aim-trainer`)

Run these commands inside this `crates` folder. Command line options for the launcher (later):
`--mode grid|twitch  --time 30|60|120  --count 25|50|100  --start`

Settings and scores are stored in `%APPDATA%\Practice\aim\` (`settings.json`, `history.jsonl`).
