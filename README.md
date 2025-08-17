# PCA9546A Driver for Rust

[![Crates.io](https://img.shields.io/crates/v/pca9546a.svg)](https://crates.io/crates/pca9546a)
[![Documentation](https://docs.rs/pca9546a/badge.svg)](https://docs.rs/pca9546a)
[![Build Status](https://github.com/IvanLi-CN/pca9546a-rs/workflows/Build/badge.svg)](https://github.com/IvanLi-CN/pca9546a-rs/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A Rust driver for the **PCA9546A** 4-channel I2C multiplexer/switch based on [embedded-hal](https://crates.io/crates/embedded-hal).

## 🔧 What is PCA9546A

The PCA9546A is a 4-channel I2C multiplexer that allows you to connect multiple I2C devices with the same address to a single I2C bus. This is particularly useful when you need to use multiple identical sensors or devices that cannot have their addresses changed.

**Common Use Cases:**

- Multiple identical sensors (temperature, humidity, etc.)
- Multiple displays with the same I2C address
- Expanding I2C bus capacity
- Isolating I2C devices to prevent conflicts

## ✨ Features

- 🔄 **Dual Mode Support**: Both `async` and `sync` operation modes
- 🚫 **`no_std` Compatible**: Perfect for embedded systems
- 🎯 **Simple API**: Easy-to-use channel switching
- 📍 **Address Calculation**: Built-in address calculation for A0/A1/A2 pins
- 🧪 **Well Tested**: Comprehensive test coverage
- 📚 **Documented**: Full API documentation with examples

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
pca9546a = "0.1.0"

# For async support (default)
pca9546a = { version = "0.1.0", features = ["async"] }

# For sync only
pca9546a = { version = "0.1.0", default-features = false }
```

## 🚀 Quick Start

### Hardware Setup

Connect your PCA9546A to your microcontroller:

| MCU Pin | PCA9546A Pin | Description |
|---------|--------------|-------------|
| SDA     | SDA          | I2C Data    |
| SCL     | SCL          | I2C Clock   |
| 3.3V    | VCC          | Power       |
| GND     | GND          | Ground      |
| GPIO    | A0/A1/A2     | Address pins (optional) |

### Address Configuration

The PCA9546A address is determined by the A0, A1, and A2 pins:

```rust
use pca9546a::get_address;

// All address pins to GND (default)
let address = get_address(false, false, false); // 0x70

// A1 pin to VCC, others to GND
let address = get_address(false, true, false);  // 0x72

// All address pins to VCC
let address = get_address(true, true, true);    // 0x77
```

### Basic Usage (Sync Mode)

```rust
use pca9546a::{PCA9546A, Channel};
use embedded_hal::i2c::I2c;

// Create the driver instance
let mut pca = PCA9546A::new(i2c, 0x70);

// Switch to channel 0
pca.set_channel(Channel::Ch0)?;

// Now you can communicate with devices on channel 0
// ... your sensor communication code ...

// Switch to channel 1
pca.set_channel(Channel::Ch1)?;

// Disable all channels
pca.set_channel(Channel::None)?;

// Read current active channel
let current = pca.get_channel()?;
println!("Current channel: {:?}", current);
```

### Async Usage

```rust
use pca9546a::{PCA9546A, Channel};
use embedded_hal_async::i2c::I2c;

// Create the driver instance
let mut pca = PCA9546A::new(i2c, 0x70);

// Switch to channel 0 (async)
pca.set_channel(Channel::Ch0).await?;

// Read current channel (async)
let current = pca.get_channel().await?;
```

## 📖 Detailed Examples

### Multiple Sensors Example

```rust
use pca9546a::{PCA9546A, Channel, get_address};

// Setup PCA9546A with address pins A1=HIGH, others=LOW
let address = get_address(false, true, false); // 0x72
let mut pca = PCA9546A::new(i2c, address);

// Read from sensor on channel 0
pca.set_channel(Channel::Ch0)?;
let temp1 = read_temperature_sensor(&mut i2c, 0x48)?;

// Read from identical sensor on channel 1
pca.set_channel(Channel::Ch1)?;
let temp2 = read_temperature_sensor(&mut i2c, 0x48)?;

// Read from sensor on channel 2
pca.set_channel(Channel::Ch2)?;
let temp3 = read_temperature_sensor(&mut i2c, 0x48)?;

// Disable all channels when done
pca.set_channel(Channel::None)?;

println!("Temperatures: {}°C, {}°C, {}°C", temp1, temp2, temp3);
```

### Channel Management

```rust
use pca9546a::{PCA9546A, Channel};

let mut pca = PCA9546A::new(i2c, 0x70);

// Check which channel is currently active
match pca.get_channel()? {
    Channel::None => println!("No channel selected"),
    Channel::Ch0 => println!("Channel 0 is active"),
    Channel::Ch1 => println!("Channel 1 is active"),
    Channel::Ch2 => println!("Channel 2 is active"),
    Channel::Ch3 => println!("Channel 3 is active"),
}

// Switch between channels as needed
for channel in [Channel::Ch0, Channel::Ch1, Channel::Ch2, Channel::Ch3] {
    pca.set_channel(channel)?;
    // Communicate with devices on this channel
    // ...
}
```

## 🔧 API Reference

### Core Types

- **`PCA9546A<I2C>`**: Main driver struct
- **`Channel`**: Enum representing the 4 channels plus None

### Methods

- **`new(i2c, address)`**: Create a new driver instance
- **`set_channel(channel)`**: Switch to the specified channel
- **`get_channel()`**: Read the currently active channel
- **`get_address(a2, a1, a0)`**: Calculate I2C address from pin states

### Channel Values

| Channel | Value | Description |
|---------|-------|-------------|
| `None`  | 0x00  | All channels disabled |
| `Ch0`   | 0x01  | Channel 0 active |
| `Ch1`   | 0x02  | Channel 1 active |
| `Ch2`   | 0x04  | Channel 2 active |
| `Ch3`   | 0x08  | Channel 3 active |

## 🐛 Troubleshooting

### Common Issues

**Problem**: Device not responding after channel switch

- **Solution**: Ensure the target device is connected to the correct channel
- **Check**: Verify channel wiring and device addresses

**Problem**: Wrong I2C address

- **Solution**: Use `get_address()` function to calculate the correct address
- **Check**: Verify A0/A1/A2 pin connections (GND = false, VCC = true)

**Problem**: Multiple channels active simultaneously

- **Note**: PCA9546A supports multiple channel activation, but this driver switches one at a time
- **Solution**: Call `set_channel(Channel::None)` to disable all, then select desired channel

### Address Reference

| A2 | A1 | A0 | Address |
|----|----|----|---------|
| 0  | 0  | 0  | 0x70    |
| 0  | 0  | 1  | 0x71    |
| 0  | 1  | 0  | 0x72    |
| 0  | 1  | 1  | 0x73    |
| 1  | 0  | 0  | 0x74    |
| 1  | 0  | 1  | 0x75    |
| 1  | 1  | 0  | 0x76    |
| 1  | 1  | 1  | 0x77    |

## 📚 Documentation

Full API documentation is available on [docs.rs](https://docs.rs/pca9546a).

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [embedded-hal](https://crates.io/crates/embedded-hal)
- Inspired by the embedded Rust community
- PCA9546A datasheet from NXP Semiconductors
