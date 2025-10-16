# iptoasn-server

A high-performance, memory-efficient IP to ASN (Autonomous System Number) lookup service written in Rust.

## Features

- 🚀 **Fast lookups** - O(log n) binary search over 670K+ ASN records
- 💾 **Memory efficient** - String interning and smart data structures keep memory usage low (~200-300MB)
- 🔄 **Auto-updates** - Periodic background refresh with conditional HTTP requests (ETag/Last-Modified)
- ⚡ **Zero-downtime updates** - Hot-swaps database without interrupting service
- 🛡️ **Resilient** - Gracefully handles network failures, falls back to cached data
- 🎯 **Thread-safe** - Concurrent reads with RwLock, scales with CPU cores
- 🔧 **Configurable** - Environment variables or TOML config file
- 📊 **Production-ready** - Health checks, structured logging, graceful shutdown

## Installation

### Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))

### Building from source

```bash
# Clone the repository
git clone https://github.com/daviddyess/iptoasn-server.git
cd iptoasn-server

# Build release binary
cargo build --release

# Run
./target/release/iptoasn-server
```

## Configuration

### Environment Variables

```bash
LISTEN_ADDR=127.0.0.1:57057              # Address to bind to
DATABASE_URL=https://iptoasn.com/data/ip2asn-combined.tsv.gz  # Database URL
REFRESH_INTERVAL=60                       # Update check interval (minutes, 0 to disable)
CACHE_DIR=cache                          # Cache directory path
RUST_LOG=info                            # Log level (error, warn, info, debug, trace)
```

### Config File (optional)

Create a `config.toml` file:

```toml
listen_addr = "127.0.0.1:57057"
database_url = "https://iptoasn.com/data/ip2asn-combined.tsv.gz"
refresh_interval = 60
cache_dir = "cache"
```

Environment variables take precedence over config file settings.

## Usage

### Quick Start

```bash
# Run with defaults
cargo run --release

# Run with custom settings
LISTEN_ADDR="0.0.0.0:8080" REFRESH_INTERVAL=30 cargo run --release

# Run with debug logging
RUST_LOG=debug cargo run --release
```

### API Endpoints

#### Lookup IP Address

```bash
GET /v1/as/ip/{ip}
```

**Example:**
```bash
curl http://127.0.0.1:57057/v1/as/ip/8.8.8.8
```

**Response:**
```json
{
  "ip": "8.8.8.8",
  "announced": true,
  "first_ip": "8.8.8.0",
  "last_ip": "8.8.8.255",
  "as_number": 15169,
  "as_country_code": "US",
  "as_description": "GOOGLE"
}
```

**Not found response:**
```json
{
  "ip": "192.0.2.1",
  "announced": false
}
```

#### Health Check

```bash
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "records": 677059
}
```

#### Index Page

```bash
GET /
```

Returns an HTML page with API documentation.

## Development

### Running Tests

```bash
cargo test
```

### Running with Debug Logs

```bash
RUST_LOG=debug cargo run
```

### Project Structure

```
iptoasn-server/
├── src/
│   ├── main.rs              # Entry point & orchestration
│   ├── lib.rs               # Library exports
│   ├── error.rs             # Error types
│   ├── config.rs            # Configuration management
│   ├── shutdown.rs          # Graceful shutdown handler
│   ├── database/
│   │   ├── mod.rs           # Database module exports
│   │   ├── fetcher.rs       # HTTP fetching with caching
│   │   ├── parser.rs        # TSV parsing & string interning
│   │   ├── store.rs         # Lookup data structure
│   │   └── updater.rs       # Auto-update background task
│   └── server/
│       ├── mod.rs           # Server module exports
│       ├── handlers.rs      # HTTP request handlers
│       └── response.rs      # Response types
├── cache/                   # Database cache (auto-created)
├── Cargo.toml
└── config.toml              # Optional config file
```

## Production Deployment

### Build Optimized Binary

```bash
cargo build --release
```

### Systemd Service (Linux)

Create `/etc/systemd/system/iptoasn.service`:

```ini
[Unit]
Description=IP to ASN Lookup Service
After=network.target

[Service]
Type=simple
User=iptoasn
WorkingDirectory=/opt/iptoasn-server
Environment="RUST_LOG=info"
Environment="LISTEN_ADDR=0.0.0.0:57057"
Environment="REFRESH_INTERVAL=60"
ExecStart=/opt/iptoasn-server/iptoasn-server
Restart=on-failure
RestartSec=5s

[Install]
WantedBy=multi-user.target
```

Enable and start:

```bash
sudo systemctl enable iptoasn
sudo systemctl start iptoasn
sudo systemctl status iptoasn
```

## Data Source

This service uses the IP to ASN database from [iptoasn.com](https://iptoasn.com/), which provides:
- IPv4 and IPv6 address ranges
- ASN numbers and descriptions
- Country codes
- Regular updates

## License

MIT License - see LICENSE file for details

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
