use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(client: &mut Client, output: &Output) -> Result<()> {
    let resp = client.get("/v1/bella/version", ApiGroup::Bella).await?;
    output.print_json(&resp)
}
