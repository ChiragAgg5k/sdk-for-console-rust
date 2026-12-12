```rust
use appwrite_console::Client;
use appwrite_console::services::Sites;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sites = Sites::new(&client);

    let result = sites.update(
        "<SITE_ID>",
        "<NAME>",
        appwrite_console::enums::Framework::Analog,
        Some(false), // optional
        Some(false), // optional
        Some(1), // optional
        Some("<INSTALL_COMMAND>"), // optional
        Some("<BUILD_COMMAND>"), // optional
        Some("<START_COMMAND>"), // optional
        Some("<OUTPUT_DIRECTORY>"), // optional
        Some(appwrite_console::enums::BuildRuntime::Node145), // optional
        Some(appwrite_console::enums::Adapter::Static), // optional
        Some("<FALLBACK_FILE>"), // optional
        Some("<INSTALLATION_ID>"), // optional
        Some("<PROVIDER_REPOSITORY_ID>"), // optional
        Some("<PROVIDER_BRANCH>"), // optional
        Some(false), // optional
        Some("<PROVIDER_ROOT_DIRECTORY>"), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some("s-1vcpu-512mb"), // optional
        Some("s-1vcpu-512mb"), // optional
        Some(0), // optional
        Some(vec![appwrite_console::enums::ProjectKeyScopes::ProjectRead]), // optional
        Some("<DESCRIPTION>"), // optional
        Some(false), // optional
        Some(false), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
