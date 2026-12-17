# stagelinq

[StageLinQ](https://www.denondj.com/stagelinq) is the network protocol over which Denon DJ /
Engine DJ units (an SC LIVE 4 in standalone mode, Prime players and mixers) tell other programs
what they do. This crate finds units on the network and reads what they say: which track is on
each deck, whether it plays, its tempo, key and playhead, the mixer's faders, and every other
value of the unit's StateMap.

It only reads: StageLinQ gives no way to control a unit.

The protocol is not published. This follows what the open implementations of it found
([chrisle/StageLinq](https://github.com/chrisle/StageLinq),
[icedream/go-stagelinq](https://github.com/icedream/go-stagelinq)) and was checked on an
SC LIVE 4 with Engine OS 5.4.

## Use

```rust,no_run
use stagelinq::{Follower, Identity, Status};

#[tokio::main]
async fn main() {
    // Finds the first unit that announces itself and stays connected to it.
    let follower = Follower::start(Identity::new("my-app", "My App", "1.0.0"));
    let mut changes = follower.watch();
    while changes.changed().await.is_ok() {
        if let Status::Connected(unit) = &*changes.borrow() {
            for deck in &unit.decks {
                println!("deck {}: {} – {} at {:.2} BPM, {:.1} s",
                    deck.number, deck.artist, deck.title, deck.bpm, deck.position);
            }
        }
    }
}
```

`cargo run --example follow` prints what a unit on the network says.

- `codec`: the wire format, no I/O (discovery announcements, the service directory, StateMap,
  BeatInfo).
- `net`: the connections (`Discovery`, `Directory`, `StateMap`, `BeatInfo`).
- `follow`: `Follower`, which finds a unit, stays connected to it (and finds the next one when
  it goes away) and keeps its state: the decks (`Unit`, `Deck`), every StateMap value as it came
  (`Unit::values`) and the latest BeatInfo frame (`Unit::beats`).
- `paths`: the StateMap paths that are known.

## Network

The unit and the computer have to be on the same network. With a direct cable, the computer has
to hand out an address (NetworkManager: the connection's IPv4 method "Shared") or both use
link-local addresses, and UDP port 51337 must not be blocked by a firewall (the unit's services
are TCP connections made from the computer).

## Releases

A push to `main` whose `Cargo.toml` version is not on crates.io yet publishes that version
(through crates.io's trusted publishing, `.github/workflows/release.yml`) and tags it `vX.Y.Z`.

## License

AGPL-3.0-only.
