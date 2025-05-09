use aw_client_rust::AwClient;
use aw_models::{Bucket, Event};
use chrono::TimeDelta;
use serde_json::{Map, Value};
use clap::Parser;

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    #[clap(short, long)]
    testing: bool,

    #[clap(short, long)]
    port: Option<u16>,
}

async fn create_bucket(
    aw_client: &AwClient,
    bucket_id: String,
    event_type: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let res = aw_client
        .create_bucket(&Bucket {
            id: bucket_id,
            bid: None,
            _type: event_type,
            data: Map::new(),
            metadata: Default::default(),
            last_updated: None,
            hostname: "".to_string(),
            client: "aw-watcher-router-mac".to_string(),
            created: None,
            events: None,
        })
        .await?;

    Ok(res)
}

/// Acquire the router MAC address
async fn get_router_mac() -> String {

    match netdev::get_default_gateway() {
        Ok(gateway) => {
            gateway.mac_addr.address()
        }
        Err(e) => {
            println!("Error getting router MAC address: {}", e);
            "00:00:00:00:00:00".to_string()
        }
    }
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let port = args.port.unwrap_or(5600);
    if args.testing {
        println!("Testing mode enabled.");
    }

    let aw_client = AwClient::new("localhost", port, "aw-watch-router-mac").unwrap();
    let bucket_id = format!("aw-watch-router-mac-bucket_{}", aw_client.hostname);
    let event_type = "router-mac".to_string();

    // try three times with 20 seconds delay between each attempt
    for _ in 0..3 {
        match create_bucket(&aw_client, bucket_id.clone(), event_type.clone()).await {
            Ok(_) => {
                println!("Bucket ok.");
                break;
            }
            Err(e) => {
                println!("Error creating bucket: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(20)).await;
            }
        }
    }


    loop {
        let mut event_data = Map::new();

        event_data.insert(
            "title".to_string(),
            Value::String(get_router_mac().await),
        );
        let event = Event {
            id: None,
            timestamp: chrono::Utc::now(),
            duration: TimeDelta::seconds(0),
            data: event_data,
        };
        aw_client.heartbeat(&bucket_id, &event, 130.0).await.unwrap();
        println!("Inserted event: {:?}", event);

        // Wait for 1 minute...
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;

    }

    // Delete the bucket
    // aw_client.delete_bucket(&bucket_id).await.unwrap();
}
