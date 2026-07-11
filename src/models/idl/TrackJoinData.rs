pub mod TrackJoinData{#[derive(Debug, dust_dds::infrastructure::type_support::DdsType, Clone, serde::Serialize, serde::Deserialize)]
#[dust_dds(name = "TrackJoinData::TrackData")]
pub struct TrackData {pub primitiveTrackId:u16,pub isMotherTrack:bool,}
#[derive(Debug, dust_dds::infrastructure::type_support::DdsType, Clone, serde::Serialize, serde::Deserialize)]
#[dust_dds(name = "TrackJoinData::Message")]
pub struct Message {#[dust_dds(key)]pub trackNumber:u16,pub trackList:Vec<TrackData>,pub identity:u16,pub generalType:u16,pub category:u16,pub activity:u16,pub privateCode:String,}
}