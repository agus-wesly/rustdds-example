#![allow(non_snake_case, dead_code)]include!(concat!("models", "/idl/TacticalFigureData.rs"));include!(concat!("models", "/idl/TrackJoinData.rs"));
pub mod topic_registry {
    use dust_dds::domain::domain_participant::DomainParticipant;
    use dust_dds::infrastructure::qos::{QosKind, TopicQos};
    use dust_dds::listener::NO_LISTENER;
    use dust_dds::infrastructure::status::NO_STATUS;

    pub fn create_topic_by_idl(
        participant: &DomainParticipant,
        idl_filename: &str,
        topic_name: &str,
        topic_qos: TopicQos,
    ) -> Result<(), String> {
        match idl_filename {
            "TacticalFigureData.idl" => participant
                .create_topic::<super::TacticalFigureData::Message>(topic_name, "TacticalFigureDataType", QosKind::Specific(topic_qos), NO_LISTENER, NO_STATUS)
                .map(|_| ())
                .map_err(|e| format!("create_topic failed for '{topic_name}': {:?}", e)),
            "TrackJoinData.idl" => participant
                .create_topic::<super::TrackJoinData::Message>(topic_name, "TrackJoinDataType", QosKind::Specific(topic_qos), NO_LISTENER, NO_STATUS)
                .map(|_| ())
                .map_err(|e| format!("create_topic failed for '{topic_name}': {:?}", e)),
            other => Err(format!("Unknown idlFileName in config: {other}")),
        }
    }
}
