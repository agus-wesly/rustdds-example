mod generated;

use serde_json::{self, Value};
use std::{thread, time};
use std::fs::{self};

use dust_dds::{
    domain::domain_participant_factory::DomainParticipantFactory,
    domain::domain_participant::{DomainParticipant},
    listener::NO_LISTENER,
    infrastructure::{qos::QosKind, status::NO_STATUS},
};

fn init_opendds_topics(participant: &DomainParticipant) {
    let buf_s = fs::read_to_string("topics.json").expect("Configuration file not found");
    let topics: Value = serde_json::from_str(&buf_s).expect("Invalid json");

    let Value::Array(topics) = topics else {
        panic!("Expected topics.json to contain a top-level array");
    };

    for topic in topics {
        let topic_name = topic["name"].as_str().expect("Expected string field: name");
        let idl_filename = topic["idlFileName"].as_str().expect("Expected string field: idlFileName");
        let _qos = topic.get("qos").filter(|q| q.is_object()).expect("Expected object field: qos");

        // TODO(wesly): map QoS.

        generated::topic_registry::create_topic_by_idl(participant, idl_filename, topic_name)
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

fn main() {
    let domain_id = 0;
    let participant_factory = DomainParticipantFactory::get_instance();
    let participant = participant_factory.create_participant(domain_id, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    init_opendds_topics(&participant);

    let publisher = participant.create_publisher(QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let topic1 = participant.lookup_topicdescription("TrackJoin_Message").expect("Unexpected not found").expect("Unexpected not found");
    let writer1 = publisher.create_datawriter::<generated::TrackJoinData::Message>(&topic1, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let writer2 = publisher.create_datawriter::<generated::TrackJoinData::Message>(&topic1, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    let pubs = thread::spawn(move || {
        loop {
            let data = r#"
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
            let hello_world: generated::TrackJoinData::Message = serde_json::from_str(data).expect("Failed to parse json file");
            writer1.write(hello_world.clone(), None).unwrap();
            writer2.write(hello_world.clone(), None).unwrap();
            println!("Writed");
            thread::sleep(time::Duration::from_secs(1));
        }
    });

    let _ = pubs.join();
}
