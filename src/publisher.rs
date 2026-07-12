mod generated;
mod support;

use serde_json::{self, Value};
use std::{thread, time};
use std::fs::{self};
use std::collections::HashMap;
use std::sync::LazyLock;

use dust_dds::{
    domain::domain_participant_factory::DomainParticipantFactory,
    domain::domain_participant::{DomainParticipant},
    listener::NO_LISTENER,
    infrastructure::{qos::QosKind, qos::DataWriterQos, status::NO_STATUS, qos_policy},
    topic_definition::topic_description::TopicDescription,
    publication::publisher::Publisher
};

static RELIABILITY_QOS: LazyLock<HashMap<&'static str, qos_policy::ReliabilityQosPolicyKind>> =
    LazyLock::new(|| {
        let mut map = HashMap::new();
        map.insert("reliable", qos_policy::ReliabilityQosPolicyKind::Reliable);
        map.insert("best_effort", qos_policy::ReliabilityQosPolicyKind::BestEffort);
        map
    });

static DURABILITY_QOS: LazyLock<HashMap<&'static str, qos_policy::DurabilityQosPolicyKind>> =
    LazyLock::new(|| {
        let mut map = HashMap::new();
        map.insert("volatile", qos_policy::DurabilityQosPolicyKind::Volatile);
        map.insert("transient_local", qos_policy::DurabilityQosPolicyKind::TransientLocal);
        map.insert("transient", qos_policy::DurabilityQosPolicyKind::Transient);
        map.insert("persistent", qos_policy::DurabilityQosPolicyKind::Persistent);
        map
    });

fn init_opendds_topics(participant: &DomainParticipant) {
    let topic_config_filename = "config/topics.json";
    let buf_str = fs::read_to_string(topic_config_filename).expect("Configuration file not found");
    let topics: Value = serde_json::from_str(&buf_str).expect(&format!("Invalid {topic_config_filename} content"));

    let Value::Array(topics) = topics else {
        panic!("Expected topics.json to contain a top-level array");
    };

    for topic in topics {
        let mut default_topic_qos = participant.get_default_topic_qos().expect("Cannot get default topic QoS");
        let topic_name = topic["name"].as_str().expect("Expected string field: name");
        let idl_filename = topic["idlFileName"].as_str().expect("Expected string field: idlFileName");
        let qos = topic.get("qos").filter(|q| q.is_object()).expect("Expected object field: qos");

        if let Some(reliability_qos) = qos.get("reliability") {
            if let Value::String(reliability_qos) = reliability_qos {
                default_topic_qos.reliability.kind = RELIABILITY_QOS.get(reliability_qos.to_string().as_str()).expect("Invalid RELIABILITY qos value").clone();
            }
        }

        if let Some(durability_qos) = qos.get("durability") {
            if let Value::String(durability_qos) = durability_qos {
                default_topic_qos.durability.kind = DURABILITY_QOS.get(durability_qos.to_string().as_str()).expect("Invalid DURABILITY qos value").clone();
            }
        }

        // TODO(wesly): Setup for more QoS

        generated::topic_registry::create_topic_by_idl(participant, idl_filename, topic_name, default_topic_qos)
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

fn publish(publisher: &Publisher, topic_desc: &TopicDescription, writer_qos: &DataWriterQos) {
    let writer1 = publisher.create_datawriter::<generated::TrackJoinData::Message>(topic_desc, QosKind::Specific(writer_qos.clone()), NO_LISTENER, NO_STATUS).unwrap();
    let writer2 = publisher.create_datawriter::<generated::TrackJoinData::Message>(topic_desc, QosKind::Specific(writer_qos.clone()), NO_LISTENER, NO_STATUS).unwrap();

    loop {
        let raw_str_data = r#"
        {
            "trackNumber": 1,
            "trackList": [
            {
                "primitiveTrackId": 100,
                "isMotherTrack": true
            },
            {
                "primitiveTrackId": 101,
                "isMotherTrack": false
            }
            ],
            "identity": 0,
            "identityTwo": 20,
            "generalType": 30,
            "category": 40,
            "activity": 50,
            "privateCode": "ABC123"
        }
        "#;
        let hello_world: generated::TrackJoinData::Message = serde_json::from_str(raw_str_data).expect("Failed to parse json file");
        writer1.write(hello_world.clone(), None).unwrap();
        writer2.write(hello_world.clone(), None).unwrap();
        println!("Writed !");
        thread::sleep(time::Duration::from_secs(1));
    }
}

fn main() {
    let domain_id = 0;
    let participant_factory = DomainParticipantFactory::get_instance();
    let participant = participant_factory.create_participant(domain_id, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    init_opendds_topics(&participant);

    let publisher = participant.create_publisher(QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let topic_desc = participant.lookup_topicdescription("TrackJoin_Message").expect("Unexpected not found").expect("Unexpected not found");

    let TopicDescription::Topic(ref topic1) = topic_desc else {
        panic!("Expected Topic");
    };

    let topic_qos = topic1.get_qos().unwrap();
    let mut writer_qos = publisher.get_default_datawriter_qos().unwrap();
    writer_qos.reliability = topic_qos.reliability;
    writer_qos.durability = topic_qos.durability;
    writer_qos.deadline = topic_qos.deadline;
    writer_qos.latency_budget = topic_qos.latency_budget;
    writer_qos.liveliness = topic_qos.liveliness;
    writer_qos.destination_order = topic_qos.destination_order;
    writer_qos.history = topic_qos.history;
    writer_qos.resource_limits = topic_qos.resource_limits;
    writer_qos.transport_priority = topic_qos.transport_priority;
    writer_qos.lifespan = topic_qos.lifespan;
    writer_qos.ownership = topic_qos.ownership;

    let pubs = thread::spawn(move || {
        publish(&publisher, &topic_desc, &writer_qos);
    });

    // UI Code
    // --------------------------------------------------------------------------
    support::simple_init(file!(), move |_, ui| {
        ui.window("Hello world")
            .size([300.0, 100.0], imgui::Condition::FirstUseEver)
            .build(|| {
                ui.text("Hello world!");
                ui.text("こんにちは世界！");
                ui.text("This...is...imgui-rs!");
                ui.separator();
                let mouse_pos = ui.io().mouse_pos;
                ui.text(format!(
                    "Mouse Position: ({:.1},{:.1})",
                    mouse_pos[0], mouse_pos[1]
                ));
            });
    });

    let _ = pubs.join();
}
