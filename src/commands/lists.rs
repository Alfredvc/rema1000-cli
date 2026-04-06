use anyhow::Result;
use chrono::Utc;
use uuid::Uuid;
use crate::cli::ListsCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;

pub async fn run(cmd: &ListsCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        ListsCommands::List => {
            let resp = client.get("/shoppinglist/lists", ApiGroup::Bella).await?;
            output.print_json(&resp)
        }
        ListsCommands::Get { list_id } => {
            let path = format!("/shoppinglist/{}", list_id);
            let resp = client.get(&path, ApiGroup::Bella).await?;
            output.print_json(&resp)
        }
        ListsCommands::Create { name, emoji, theme } => {
            let list_id = Uuid::new_v4().to_string().to_uppercase();
            let event = serde_json::json!({
                "data": {
                    "action": "CreateList",
                    "list": {
                        "description": "",
                        "emoji": emoji,
                        "name": name,
                        "theme": theme,
                        "image": ""
                    },
                    "listId": list_id
                },
                "metadata": {
                    "copyToOthers": true,
                    "source": "App",
                    "version": "1.0"
                },
                "timestamp": Utc::now().timestamp_millis()
            });
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ListsCommands::Delete { list_id } => {
            let event = serde_json::json!({
                "data": {
                    "action": "DeleteList",
                    "listId": list_id
                },
                "metadata": {
                    "copyToOthers": true,
                    "source": "App",
                    "version": "1.0"
                },
                "timestamp": Utc::now().timestamp_millis()
            });
            let resp = client
                .post_json("/shoppinglist/events", &event, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ListsCommands::Share { list_id, name } => {
            let body = serde_json::json!({
                "invitationCreatedBy": name,
                "listId": list_id
            });
            let resp = client
                .post_json("/shoppinglist/generatelink", &body, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        ListsCommands::Image {
            list_id,
            output: output_path,
        } => {
            let path = format!("/shoppinglist/image?listId={}", list_id);
            let bytes = client.get_bytes(&path, ApiGroup::Bella).await?;
            output.write_binary(&bytes, output_path.as_deref())
        }
    }
}
