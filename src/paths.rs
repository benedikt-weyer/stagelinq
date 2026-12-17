//! The paths of the StateMap that are known: what open implementations of StageLinQ
//! (chrisle/StageLinq, icedream/go-stagelinq) have seen units answer to. A unit answers only
//! the ones it has; subscribing to the others does no harm. [`all`] is what the [`Follower`]
//! subscribes to.
//!
//! [`Follower`]: crate::Follower

/// Paths about the unit as a whole.
pub const GLOBAL: &[&str] = &[
    "/Engine/DeckCount",
    "/Engine/Master/MasterTempo",
    "/Engine/Sync/Network/MasterStatus",
    "/Mixer/CrossfaderPosition",
    "/Mixer/NumberOfChannels",
    "/Mixer/ChannelAssignment1",
    "/Mixer/ChannelAssignment2",
    "/Mixer/ChannelAssignment3",
    "/Mixer/ChannelAssignment4",
    "/Client/Librarian/DevicesController/CurrentDevice",
    "/Client/Librarian/DevicesController/HasSDCardConnected",
    "/Client/Librarian/DevicesController/HasUsbDeviceConnected",
    "/Client/Preferences/LayerA",
    "/Client/Preferences/LayerB",
    "/Client/Preferences/Player",
    "/Client/Preferences/PlayerJogColorA",
    "/Client/Preferences/PlayerJogColorB",
    "/Client/Preferences/Profile/Application/PlayerColor1",
    "/Client/Preferences/Profile/Application/PlayerColor1A",
    "/Client/Preferences/Profile/Application/PlayerColor1B",
    "/Client/Preferences/Profile/Application/PlayerColor2",
    "/Client/Preferences/Profile/Application/PlayerColor2A",
    "/Client/Preferences/Profile/Application/PlayerColor2B",
    "/Client/Preferences/Profile/Application/PlayerColor3",
    "/Client/Preferences/Profile/Application/PlayerColor3A",
    "/Client/Preferences/Profile/Application/PlayerColor3B",
    "/Client/Preferences/Profile/Application/PlayerColor4",
    "/Client/Preferences/Profile/Application/PlayerColor4A",
    "/Client/Preferences/Profile/Application/PlayerColor4B",
    "/Client/Preferences/Profile/Application/SyncMode",
];

/// Paths of each deck, after `/Engine/DeckN/`.
pub const DECK: &[&str] = &[
    "CurrentBPM",
    "DeckIsMaster",
    "ExternalMixerVolume",
    "ExternalScratchWheelTouch",
    "Pads/View",
    "Play",
    "PlayState",
    "PlayStatePath",
    "Speed",
    "SpeedNeutral",
    "SpeedOffsetDown",
    "SpeedOffsetUp",
    "SpeedRange",
    "SpeedState",
    "SyncMode",
    "Track/ArtistName",
    "Track/Bleep",
    "Track/CuePosition",
    "Track/CurrentBPM",
    "Track/CurrentKeyIndex",
    "Track/CurrentLoopInPosition",
    "Track/CurrentLoopOutPosition",
    "Track/CurrentLoopSizeInBeats",
    "Track/KeyLock",
    "Track/LoopEnableState",
    "Track/Loop/QuickLoop1",
    "Track/Loop/QuickLoop2",
    "Track/Loop/QuickLoop3",
    "Track/Loop/QuickLoop4",
    "Track/Loop/QuickLoop5",
    "Track/Loop/QuickLoop6",
    "Track/Loop/QuickLoop7",
    "Track/Loop/QuickLoop8",
    "Track/PlayPauseLEDState",
    "Track/SampleRate",
    "Track/SongAnalyzed",
    "Track/SongLoaded",
    "Track/SongName",
    "Track/SoundSwitchGuid",
    "Track/TrackBytes",
    "Track/TrackData",
    "Track/TrackLength",
    "Track/TrackName",
    "Track/TrackNetworkPath",
    "Track/TrackURI",
    "Track/TrackWasPlayed",
];

/// Paths of each mixer channel, with `N` for its number.
pub const CHANNEL: &[&str] = &["/Mixer/CHNfaderPosition", "/Client/Mixer/CHNfaderPosition"];

/// The path of a deck's `part` (one of [`DECK`]).
pub fn deck(number: u8, part: &str) -> String {
    format!("/Engine/Deck{number}/{part}")
}

/// The path of a mixer channel's `pattern` (one of [`CHANNEL`]).
pub fn channel(number: u8, pattern: &str) -> String {
    pattern.replace('N', &number.to_string())
}

/// Every known path, for `decks` decks and channels.
pub fn all(decks: u8) -> Vec<String> {
    let mut paths: Vec<String> = GLOBAL.iter().map(|path| (*path).to_owned()).collect();
    for number in 1..=decks {
        paths.extend(DECK.iter().map(|part| deck(number, part)));
        paths.extend(CHANNEL.iter().map(|pattern| channel(number, pattern)));
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_of_a_deck_is_known_and_none_twice() {
        let paths = all(4);
        for path in crate::Deck::paths(2) {
            assert!(paths.contains(&path), "{path}");
        }
        let mut sorted = paths.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), paths.len());
        assert_eq!(channel(3, CHANNEL[0]), "/Mixer/CH3faderPosition");
    }
}
