# Mojang API Client

A Rust client library for interacting with the Mojang API to fetch Minecraft player profile information.

## Description

This project provides a simple and efficient way to retrieve Minecraft player data from Mojang's session servers. It fetches player profiles including UUID, username, and associated properties using Mojang's official API endpoints.

## Features

- 🦀 Written in Rust for performance and safety
- 🌐 Asynchronous HTTP requests using `reqwest`
- 📊 JSON deserialization with `serde`
- 🔍 Fetches player profile data from Mojang's session servers
- 🛡️ Type-safe data structures for player properties

## Prerequisites

- Rust 1.70+ (uses 2024 edition)
- Internet connection to access Mojang APIs

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd mojang-api
```

2. Build the project:
```bash
cargo build
```

## Usage

Run the application:

```bash
cargo run
```

The application will fetch profile information for a hardcoded UUID and display:
- Player UUID
- Player username
- Player properties (textures, signatures, etc.)

### Example Output

```
UUID: 069a79f444e94726a5befca90e38aaf5
Name: Notch
Properties: [LoginSuccessProperties { name: "textures", value: "...", signature: Some("...") }]
```

## Code Structure

- `main.rs` - Main application entry point
- `Data` - Struct for deserializing player profile data
- `Property` - Struct for player properties (textures, etc.)
- `LoginSuccessProperties` - Processed property data structure

## Dependencies

- [`reqwest`](https://crates.io/crates/reqwest) - HTTP client for API requests
- [`serde`](https://crates.io/crates/serde) - Serialization/deserialization framework
- [`serde_json`](https://crates.io/crates/serde_json) - JSON support for serde
- [`tokio`](https://crates.io/crates/tokio) - Asynchronous runtime

## API Endpoints

The application currently uses:
- `https://sessionserver.mojang.com/session/minecraft/profile/{uuid}` - Fetch player profile

## Configuration

To fetch data for a different player, modify the `UUID` constant in `main.rs`:

```rust
const UUID: &str = "your-player-uuid-here";
```

## Error Handling

The application includes basic error handling for:
- Network connection issues
- JSON parsing errors
- HTTP response errors

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is open source and available under the [MIT License](LICENSE).

## Disclaimer

This project is not affiliated with Mojang Studios or Microsoft. It's an unofficial client for educational and development purposes.

## Resources

- [Mojang API Documentation](https://wiki.vg/Mojang_API)
- [Minecraft Wiki - Mojang API](https://minecraft.wiki/w/Mojang_API)
- [Rust Documentation](https://doc.rust-lang.org/)
