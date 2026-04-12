use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rema", about = "CLI for the REMA 1000 API")]
pub struct Cli {
    /// Force compact JSON output
    #[arg(long, global = true)]
    pub json: bool,

    /// Filter output to specific fields (comma-separated)
    #[arg(long, global = true)]
    pub fields: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Authentication management
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },
    /// App version and maintenance status
    Version,
    /// Customer profile
    Customer {
        #[command(subcommand)]
        command: CustomerCommands,
    },
    /// Available offers and missions
    Offers {
        #[command(subcommand)]
        command: OffersCommands,
    },
    /// Sales campaigns
    Campaigns {
        #[command(subcommand)]
        command: CampaignsCommands,
    },
    /// Product search and images
    Articles {
        #[command(subcommand)]
        command: ArticlesCommands,
    },
    /// Store information
    Stores {
        #[command(subcommand)]
        command: StoresCommands,
    },
    /// Transaction history
    Transactions {
        #[command(subcommand)]
        command: TransactionsCommands,
    },
    /// Shopping lists
    Lists {
        #[command(subcommand)]
        command: ListsCommands,
    },
    /// Shopping list items
    Items {
        #[command(subcommand)]
        command: ItemsCommands,
    },
}

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Log in via browser-based phone authentication
    Login,
    /// Show current authentication status
    Status,
    /// Delete saved tokens
    Logout,
}

#[derive(Subcommand)]
pub enum CustomerCommands {
    /// Full customer profile
    Get,
    /// Bonus balance and primary store
    Minimal,
    /// Update customer profile
    Update {
        /// Workplace ID to set as home store
        #[arg(long)]
        home_store: i64,
    },
}

#[derive(Subcommand)]
pub enum OffersCommands {
    /// List available offers, missions, and price cuts
    List,
}

#[derive(Subcommand)]
pub enum CampaignsCommands {
    /// List sales campaigns with products
    List {
        /// Campaign type filter
        #[arg(long, default_value = "SP")]
        r#type: String,
        /// Exclude full offer/product details
        #[arg(long)]
        no_offers: bool,
        /// Exclude feed data
        #[arg(long)]
        no_feed: bool,
    },
}

#[derive(Subcommand)]
pub enum ArticlesCommands {
    /// Search for products
    Search {
        /// Search query
        query: String,
        /// Max results
        #[arg(long, default_value_t = 20)]
        rows: u32,
    },
    /// Get product image by GTIN
    Image {
        /// Product GTIN/barcode
        gtin: String,
        /// Image quality: 1=thumbnail, 2=higher
        #[arg(long, default_value_t = 2)]
        quality: u32,
        /// Return PNG instead of WebP
        #[arg(long)]
        no_webp: bool,
        /// Write to file instead of stdout
        #[arg(long)]
        output: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum StoresCommands {
    /// Store details by workplace ID
    Get {
        /// Internal workplace ID
        workplace_id: i64,
    },
    /// Search stores by zipcode, number, or name
    Search {
        /// Search query
        query: String,
    },
    /// Weekly opening hours by store number
    Hours {
        /// Store number
        store_number: String,
    },
}

#[derive(Subcommand)]
pub enum TransactionsCommands {
    /// Transaction history headers
    List,
    /// Get line items for a single transaction
    Get {
        /// Transaction ID (from `customer get` → `member.lastTransaction`, or `transactions list`)
        transaction_id: i64,
    },
}

#[derive(Subcommand)]
pub enum ListsCommands {
    /// List all shopping lists
    List,
    /// Get shopping list with items
    Get {
        /// Shopping list ID
        list_id: String,
    },
    /// Create a new shopping list
    Create {
        /// List name
        name: String,
        /// Emoji for the list
        #[arg(long, default_value = "\u{1F6D2}")]
        emoji: String,
        /// Color theme: RED, BLUE, PURPLE
        #[arg(long, default_value = "BLUE")]
        theme: String,
    },
    /// Delete a shopping list
    Delete {
        /// Shopping list ID
        list_id: String,
    },
    /// Generate a share/invite link
    Share {
        /// Shopping list ID
        list_id: String,
        /// Inviter display name
        #[arg(long)]
        name: String,
    },
    /// Get list custom image
    Image {
        /// Shopping list ID
        list_id: String,
        /// Write to file instead of stdout
        #[arg(long)]
        output: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ItemsCommands {
    /// Add an item to a shopping list
    Add {
        /// Shopping list ID
        list_id: String,
        /// Item name
        name: String,
        /// Product GTIN (for product-linked items)
        #[arg(long, default_value = "")]
        gtin: String,
        /// Package size or note
        #[arg(long, default_value = "")]
        description: String,
        /// Quantity
        #[arg(long, default_value_t = 1)]
        quantity: u32,
        /// Store department code
        #[arg(long, default_value_t = 0)]
        store_area: u32,
    },
    /// Update an item (check off, change quantity, etc.)
    Update {
        /// Shopping list ID
        list_id: String,
        /// Item ID
        item_id: String,
        /// Set state: Active or Inactive
        #[arg(long)]
        state: Option<String>,
        /// New item name
        #[arg(long)]
        name: Option<String>,
        /// New quantity
        #[arg(long)]
        quantity: Option<u32>,
    },
    /// Delete an item from a list
    Delete {
        /// Shopping list ID
        list_id: String,
        /// Item ID
        item_id: String,
    },
    /// Delete all checked-off (inactive) items
    Clear {
        /// Shopping list ID
        list_id: String,
    },
    /// Uncheck all items (set all active)
    Activate {
        /// Shopping list ID
        list_id: String,
    },
}
