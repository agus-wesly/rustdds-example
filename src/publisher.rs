mod generated;

use serde_json;
use serde::{Deserialize, Serialize};
use std::{thread, time};

use dust_dds::{
    domain::domain_participant_factory::DomainParticipantFactory,
    listener::NO_LISTENER,
    infrastructure::{qos::QosKind, status::NO_STATUS, type_support::DdsType},
};

macro_rules! _create_topic {
    ($topic_name: expr, $idl_name: expr, $qos: expr) => {
        {
            println!(r#"
            let qos = QosPolicyBuilder::new()
                .reliability(Reliability::Reliable {{
                    max_blocking_time: rustdds::Duration::from_secs(1),
                }})
            .build();"#);

            println!(r#"
            let topic = domain_participant
                .create_topic(
                    "{name}Data_Msg".to_string(),  // topic name
                    "{name}Data::Msg".to_string(), // type name
                    &qos,
                    TopicKind::WithKey,
                )
                .unwrap_or_else(|e| panic!("create_topic failed: {{e:?}}"));

            let publisher = domain_participant.create_publisher(&qos).unwrap();
            let writer = publisher
                .create_datawriter_cdr::<{name}Data>(&topic, None) // None = get qos policy from publisher
                .unwrap();"#, name = $idl_name)
        }
    }
}

macro_rules! _init_opendds {
    () => {
        let mut f = File::open("topics.json").expect("Configuration file not found");
        let mut buf_s: String = Default::default();
        let n = f.read_to_string(&mut buf_s).expect("Cannot read the file");
        if (n <= 0) {
            panic!("Cannot read the file");
        }

        let topics: Value = serde_json::from_str(&mut buf_s).expect("Invalid json");
        if let Value::Array(topics) = topics {
            for topic in topics {
                let topic_name = &topic["name"];
                if !matches!(topic_name, Value::String(_)) {
                    panic!("Expected field : name");
                } 

                let idl_path = &topic["idlPath"];
                if !matches!(idl_path, Value::String(_)) {
                    panic!("Expected field : idlPath");
                } 

                let qos = &topic["qos"];
                if !matches!(qos, Value::Object(_)) {
                    panic!("Expected field : qos");
                } 

                create_topic!(topic_name, idl_path, qos);
            }
        } else {
            panic!("Unexpected not array");
        }
    }
}

#[derive(DdsType, Debug, Serialize, Deserialize, Clone)]
struct HelloWorldType {
    #[dust_dds(key)]
    id: u8,
    msg: String,
}

fn main() {
    let _ = generated::TrackJoinData::Message{
        identity: 0,
        identityTwo: 0,
        generalType: 0,
        category: 0,
        activity: 0,
        trackNumber: 0,
        privateCode: String::new(),
        trackList: Vec::new()
    };

    let domain_id = 0;
    let participant_factory = DomainParticipantFactory::get_instance();

    let participant = participant_factory.create_participant(domain_id, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let _ = participant.create_topic::<HelloWorldType>("HelloWorld", "HelloWorldType", QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let publisher = participant.create_publisher(QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    let topic1 = participant.lookup_topicdescription("HelloWorld").expect("Unexpected not found").expect("Unexpected not found");
    let writer1 = publisher.create_datawriter::<HelloWorldType>(&topic1, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let writer2 = publisher.create_datawriter::<HelloWorldType>(&topic1, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    let pubs = thread::spawn(move || {
        loop {
            let data = r#"
            {
                "id": 69,
                "msg": "Hellow, Sailor !"
            }"#;
            let hello_world: HelloWorldType = serde_json::from_str(data).expect("Failed to parse json file");
            writer1.write(hello_world.clone(), None).unwrap();
            writer2.write(hello_world.clone(), None).unwrap();
            println!("Writed");
            thread::sleep(time::Duration::from_secs(1));
        }
    });

    let _ = pubs.join();
}
