```rust
use appwrite_console::Client;
use appwrite_console::services::Mysql;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let mysql = Mysql::new(&client);

    let result = mysql.create_backup_policy(
        "<DATABASE_ID>",
        "<POLICY_ID>",
        "<NAME>",
        "",
        1,
        Some("full"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
