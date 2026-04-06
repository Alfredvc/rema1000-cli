use crate::cli::ArticlesCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(cmd: &ArticlesCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        ArticlesCommands::Search { query, rows } => {
            let path = format!(
                "/articlesearch/v1/search?q={}&rows={}",
                urlencoding::encode(query),
                rows
            );
            let resp = client.get(&path, ApiGroup::Bella).await?;
            output.print_json(&resp)
        }
        ArticlesCommands::Image {
            gtin,
            quality,
            no_webp,
            output: output_path,
        } => {
            let path = format!(
                "/papirfly/getproductimg?gtin={}&quality={}&webpformat={}",
                gtin, quality, !no_webp
            );
            let bytes = client.get_bytes(&path, ApiGroup::PapirflyImages).await?;
            output.write_binary(&bytes, output_path.as_deref())
        }
    }
}
