use crate::cli::CampaignsCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(cmd: &CampaignsCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        CampaignsCommands::List {
            r#type,
            no_offers,
            no_feed,
        } => {
            let path = format!(
                "/v1/papirflycampaign/campaigns?type={}&includeOffers={}&feed={}",
                r#type, !no_offers, !no_feed
            );
            let resp = client.get(&path, ApiGroup::PapirflyCampaign).await?;
            output.print_json(&resp)
        }
    }
}
