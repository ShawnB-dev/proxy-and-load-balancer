# Rust TCP Proxy & Load Balancer

A high-performance Layer 4 (TCP) load balancer and proxy server built with Rust, featuring a real-time monitoring dashboard.

## Features

- **Asynchronous Core**: Built on `Tokio` for high-throughput, non-blocking I/O.
- **Round Robin Strategy**: Efficiently distributes incoming traffic across multiple backend servers.
- **Automatic Health Checks**: Periodically probes backends to ensure traffic is only routed to healthy nodes.
- **Real-time GUI Dashboard**: Visual monitoring of connection counts and backend status using `egui`.
- **Modular Design**: Separated concerns for proxy logic, load balancing strategies, and UI.

## Architecture

- **`src/main.rs`**: Entry point that manages the background Tokio runtime and the foreground GUI event loop.
- **`src/load_balancer.rs`**: Contains the logic for backend selection and connection tracking.
- **`src/proxy.rs`**: Handles the bidirectional data transfer between clients and backends.
- **`src/backend.rs`**: Defines the backend server state and health status.

## Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo

### Running the Project

1. Clone the repository.
2. Navigate to the project folder:
   ```bash
   cd proxy-and-load-balancer
   ```
3. Run the application:
   ```bash
   cargo run
   ```

The load balancer will start listening on `127.0.0.1:8080` by default.

## License
This project is licensed under the MIT License.