```rust
use appwrite_console::Client;
use appwrite_console::services::Project;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let project = Project::new(&client);

    let result = project.create_environment(
        "<ENVIRONMENT_ID>",
        "<NAME>",
        Some(vec![appwrite_console::enums::EnvironmentResource::Database, appwrite_console::enums::EnvironmentResource::Table, appwrite_console::enums::EnvironmentResource::Column, appwrite_console::enums::EnvironmentResource::Index, appwrite_console::enums::EnvironmentResource::Bucket, appwrite_console::enums::EnvironmentResource::Team, appwrite_console::enums::EnvironmentResource::Function, appwrite_console::enums::EnvironmentResource::EnvironmentVariable]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
