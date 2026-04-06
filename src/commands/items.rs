use crate::cli::ItemsCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::{Context, Result};
use chrono::Utc;
use uuid::Uuid;

fn event_envelope(data: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "data": data,
        "metadata": {
            "copyToOthers": true,
            "source": "App",
            "version": "1.0"
        },
        "timestamp": Utc::now().timestamp_millis()
    })
}

pub async fn run(cmd: &ItemsCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        ItemsCommands::Add {
            list_id,
            name,
            gtin,
            description,
            quantity,
            store_area,
        } => {
            let item_id = Uuid::new_v4().to_string().to_uppercase();
            let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
            let event = event_envelope(serde_json::json!({
                "action": "AddItem",
                "item": {
                    "category": "",
                    "comment": description,
                    "description": description,
                    "gtin": gtin,
                    "itemId": item_id,
                    "itemName": name,
                    "quantity": quantity,
                    "state": "Active",
                    "storeArea": store_area,
                    "updatedAt": now
                },
                "listId": list_id
            }));
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ItemsCommands::Update {
            list_id,
            item_id,
            state,
            name,
            quantity,
        } => {
            let list_path = format!("/shoppinglist/{}", list_id);
            let list = client.get(&list_path, ApiGroup::Bella).await?;
            let items = list["items"]
                .as_array()
                .context("Failed to get items from list")?;
            let current_item = items
                .iter()
                .find(|i| i["itemId"].as_str() == Some(item_id))
                .context(format!("Item {} not found in list", item_id))?;

            let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
            let event = event_envelope(serde_json::json!({
                "action": "UpdateItem",
                "item": {
                    "category": current_item["category"].as_str().unwrap_or(""),
                    "comment": current_item["comment"].as_str().unwrap_or(""),
                    "description": current_item["description"].as_str().unwrap_or(""),
                    "gtin": current_item["gtin"].as_str().unwrap_or(""),
                    "itemId": item_id,
                    "itemName": name.as_deref().unwrap_or(
                        current_item["itemName"].as_str().unwrap_or("")
                    ),
                    "quantity": quantity.unwrap_or(
                        current_item["quantity"].as_u64().unwrap_or(1) as u32
                    ),
                    "state": state.as_deref().unwrap_or(
                        current_item["state"].as_str().unwrap_or("Active")
                    ),
                    "storeArea": current_item["storeArea"].as_u64().unwrap_or(0),
                    "updatedAt": now
                },
                "listId": list_id
            }));
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ItemsCommands::Delete { list_id, item_id } => {
            let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
            let event = event_envelope(serde_json::json!({
                "action": "DeleteItem",
                "item": {
                    "category": "",
                    "itemId": item_id,
                    "itemName": "",
                    "quantity": 1,
                    "state": "Active",
                    "updatedAt": now
                },
                "listId": list_id
            }));
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ItemsCommands::Clear { list_id } => {
            let event = event_envelope(serde_json::json!({
                "action": "DeleteInactiveItems",
                "listId": list_id
            }));
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ItemsCommands::Activate { list_id } => {
            let event = event_envelope(serde_json::json!({
                "action": "SetAllItemsActive",
                "listId": list_id
            }));
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
    }
}
