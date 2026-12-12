```rust
use appwrite_console::Client;
use appwrite_console::services::Migrations;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let migrations = Migrations::new(&client);

    let result = migrations.create_n_host_migration(
        vec![appwrite_console::enums::NHostMigrationResource::User],
        "<SUBDOMAIN>",
        "<REGION>",
        "<ADMIN_SECRET>",
        "<DATABASE>",
        "<USERNAME>",
        "password",
        Some(5432) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
