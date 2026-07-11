pub mod TacticalFigureData{#[derive(Debug, dust_dds::infrastructure::type_support::DdsType, Clone, serde::Serialize, serde::Deserialize)]
#[dust_dds(name = "TacticalFigureData::FigurePoint")]
pub struct FigurePoint {pub pointId:u16,pub pointName:String,pub latitude:f64,pub longitude:f64,pub altitudeLower:f64,pub altitudeUpper:f64,}
#[derive(Debug, dust_dds::infrastructure::type_support::DdsType, Clone, serde::Serialize, serde::Deserialize)]
#[dust_dds(name = "TacticalFigureData::MasterTrackData")]
pub struct MasterTrackData {pub tacticalTrackNumber:u32,pub latitude:u32,pub itude:u64,pub altitudeDepth:u32,pub speed:u16,pub courseOverGround:u16,pub offBearing:u16,pub offRange:u16,pub isTrueNorth:bool,}
#[derive(Debug, dust_dds::infrastructure::type_support::DdsType, Clone, serde::Serialize, serde::Deserialize)]
#[dust_dds(name = "TacticalFigureData::Message")]
pub struct Message {#[dust_dds(key)]pub tacticalTrackNumber:u32,#[dust_dds(key)]pub primitiveFigureNumber:u32,#[dust_dds(key)]pub linkTrackNumber:u32,pub originatorLinkTrackNumber:u32,pub figureName:String,pub privateCode:String,pub isSlaved:bool,pub masterTrackNumber:MasterTrackData,pub figureColor:u16,pub shapeType:u16,pub pointType:u16,pub pointAmplificationType:u16,pub environment:u16,pub linkStatus:u16,pub mocId:u16,pub lastUpdateTime:u64,pub deleteIndicator:bool,pub pointDataList:Vec<FigurePoint>,pub radius:f64,}
}