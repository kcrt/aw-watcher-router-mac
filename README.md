# aw-watcher-router-mac

`aw-watcher-router-mac` is a [ActivityWatch](https://activitywatch.net) client that monitors the MAC address of your network's default gateway (router) and logs it to ActivityWatch. This can be useful for tracking which network you were connected to, so that you can analyze where you spend your time.

## Features

- Periodically fetches the MAC address of the default gateway.
- Retries bucket creation if the ActivityWatch server is not immediately available.

## Prerequisites

- **Rust**: Ensure you have Rust installed. You can install it from [rust-lang.org](https://www.rust-lang.org/).
- **ActivityWatch**: An ActivityWatch app must be running and accessible. You can download it from [activitywatch.net](https://activitywatch.net/).

## Building

1.  **Clone the repository (if applicable, otherwise navigate to the project directory):**
    ```bash
    # git clone <repository-url>
    # cd aw-watcher-router-mac
    ```
2.  **Build the project:**
    ```bash
    cargo build --release
    ```
    The executable will be located at `target/release/aw-watcher-router-mac`.

## Usage

Run the watcher from your terminal:

```bash
./target/release/aw-watcher-router-mac [OPTIONS]
```

To run the watcher in the background, README of [aw-watcher-utilization](https://github.com/Alwinator/aw-watcher-utilization) may be helpful. Or, you can use `nohup` or a terminal multiplexer like `tmux` to run it in the background.

### Options:

-   `-t, --testing`: Enable testing mode. This currently prints a message to the console.
-   `-p, --port <PORT>`: Specify the port number for the ActivityWatch server. Defaults to `5600`.

### Example:

```bash
# Run with default settings
./target/release/aw-watcher-router-mac

# Run with a custom ActivityWatch port
./target/release/aw-watcher-router-mac --port 5601
```

## License

This project is licensed under the MIT License. (You can replace this with your preferred license or remove it if not applicable).
