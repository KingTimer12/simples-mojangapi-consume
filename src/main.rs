use reqwest::Client;
use serde::Deserialize;

const MOJANG_URL: &str = "https://sessionserver.mojang.com/session/minecraft/profile";
const UUID: &str = "069a79f444e94726a5befca90e38aaf5";

#[derive(Debug)]
pub struct LoginSuccessProperties<'a> {
    pub name: &'a str,
    pub value: &'a str,
    pub signature: Option<&'a str>,
}

impl<'a> From<&'a Property<'a>> for LoginSuccessProperties<'a> {
    fn from(property: &'a Property<'a>) -> Self {
        LoginSuccessProperties {
            name: property.name,
            value: property.value,
            signature: property.signature,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Property<'a> {
    name: &'a str,
    value: &'a str,
    signature: Option<&'a str>,
}

#[derive(Debug, Deserialize)]
struct Data<'a> {
    id: &'a str,
    name: &'a str,
    properties: Vec<Property<'a>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client
        .get(format!("{}/{}", MOJANG_URL, UUID))
        .send()
        .await?;
    let bytes = response.bytes().await?;
    let data: Data = serde_json::from_slice(&bytes)?;

    let properties = data
        .properties
        .iter()
        .map(|p| LoginSuccessProperties::from(p))
        .collect::<Vec<_>>();

    println!("UUID: {}", data.id);
    println!("Name: {}", data.name);
    println!("Properties: {:?}", properties);
    Ok(())
}
