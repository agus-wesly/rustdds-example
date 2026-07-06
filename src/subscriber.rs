use dust_dds::{
    domain::domain_participant_factory::DomainParticipantFactory,
    listener::NO_LISTENER,
    infrastructure::{qos::QosKind, status::NO_STATUS, type_support::DdsType, error::DdsError},
};

#[derive(Debug, DdsType)]
struct HelloWorldType {
    #[dust_dds(key)]
    id: u8,
    msg: String,
}

fn main() {
    let domain_id = 0;
    let participant_factory = DomainParticipantFactory::get_instance();

    let participant = participant_factory.create_participant(domain_id, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let topic = participant.create_topic::<HelloWorldType>("HelloWorld", "HelloWorldType", QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let subscriber = participant.create_subscriber(QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();
    let reader = subscriber.create_datareader::<HelloWorldType>(&topic, QosKind::Default, NO_LISTENER, NO_STATUS).unwrap();

    loop {
        let s = reader.read_next_sample() ;
        if let Ok(hello_world_sample) = s {
            println!("Received: {:?}", hello_world_sample.data.unwrap());
        } else if let Err(err) = s {
            match err {
                DdsError::Error(_) => {
                    break;
                }
                _ => {}
            }
        }
    }
}
