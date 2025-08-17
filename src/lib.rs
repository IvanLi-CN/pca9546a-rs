//! # PCA9546A Driver
//!
//! A Rust driver for the PCA9546A 4-channel I2C multiplexer/switch based on embedded-hal.
//!
//! The PCA9546A is a 4-channel I2C multiplexer that allows you to connect multiple I2C devices
//! with the same address to a single I2C bus. This is particularly useful when you need to use
//! multiple identical sensors or devices that cannot have their addresses changed.
//!
//! ## Features
//!
//! - Both `async` and `sync` operation modes
//! - `no_std` compatible for embedded systems
//! - Simple API for channel switching
//! - Built-in address calculation for A0/A1/A2 pins
//! - Comprehensive error handling
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use pca9546a::{PCA9546A, Channel, get_address};
//! # use embedded_hal_mock::eh1::i2c::Mock;
//! # let i2c = Mock::new(&[]);
//!
//! // Calculate address based on pin configuration
//! let address = get_address(false, true, false); // A1=HIGH, others=LOW -> 0x72
//!
//! // Create driver instance
//! let mut pca = PCA9546A::new(i2c, address);
//!
//! // Switch to channel 0
//! # #[cfg(not(feature = "async"))]
//! pca.set_channel(Channel::Ch0).unwrap();
//!
//! // Read current channel
//! # #[cfg(not(feature = "async"))]
//! let current = pca.get_channel().unwrap();
//! ```
//!
//! ## Async Usage
//!
//! When the `async` feature is enabled (default), all methods become async:
//!
//! ```rust,no_run
//! # #[cfg(feature = "async")]
//! # async fn example() {
//! use pca9546a::{PCA9546A, Channel};
//! # use embedded_hal_mock::eh1::i2c::{Mock, Transaction};
//! # let expectations = [
//! #     Transaction::write(0x70, vec![0x01]),
//! #     Transaction::read(0x70, vec![0x01]),
//! # ];
//! # let i2c = Mock::new(&expectations);
//!
//! let mut pca = PCA9546A::new(i2c, 0x70);
//!
//! // Async operations
//! pca.set_channel(Channel::Ch0).await.unwrap();
//! let current = pca.get_channel().await.unwrap();
//! # }
//! ```

#![cfg_attr(not(test), no_std)]

#[cfg(not(feature = "async"))]
use embedded_hal::i2c::I2c;
use embedded_hal::i2c::SevenBitAddress;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c;
use num_enum::TryFromPrimitive;

/// PCA9546A 4-channel I2C multiplexer driver
///
/// This struct represents a PCA9546A device connected via I2C. It provides methods
/// to switch between the 4 available channels and read the current channel state.
///
/// # Type Parameters
///
/// * `I2C` - The I2C peripheral type that implements the embedded-hal I2C traits
///
/// # Examples
///
/// ```rust,no_run
/// use pca9546a::{PCA9546A, Channel};
/// # use embedded_hal_mock::eh1::i2c::Mock;
/// # let i2c = Mock::new(&[]);
///
/// // Create a new PCA9546A instance
/// let mut pca = PCA9546A::new(i2c, 0x70);
///
/// // Switch to channel 1
/// # #[cfg(not(feature = "async"))]
/// pca.set_channel(Channel::Ch1).unwrap();
/// ```
pub struct PCA9546A<I2C> {
    i2c: I2C,
    address: SevenBitAddress,
}

/// Represents the available channels on the PCA9546A multiplexer
///
/// The PCA9546A has 4 selectable downstream channels (Ch0-Ch3) plus a "None" state
/// where all channels are disabled. Each channel corresponds to a specific bit pattern
/// that is written to the device's control register.
///
/// # Channel Values
///
/// | Channel | Value | Description |
/// |---------|-------|-------------|
/// | `None`  | 0x00  | All channels disabled |
/// | `Ch0`   | 0x01  | Channel 0 active |
/// | `Ch1`   | 0x02  | Channel 1 active |
/// | `Ch2`   | 0x04  | Channel 2 active |
/// | `Ch3`   | 0x08  | Channel 3 active |
///
/// # Examples
///
/// ```rust
/// use pca9546a::Channel;
///
/// // Different ways to specify channels
/// let channel = Channel::Ch0;
/// let disabled = Channel::None;
///
/// // Channels can be compared
/// assert_ne!(channel, disabled);
/// ```
#[repr(u8)]
#[derive(Debug, TryFromPrimitive, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// All channels disabled
    None = 0x00,
    /// Channel 0 active
    Ch0 = 0x01,
    /// Channel 1 active
    Ch1 = 0x02,
    /// Channel 2 active
    Ch2 = 0x04,
    /// Channel 3 active
    Ch3 = 0x08,
}

#[maybe_async_cfg::maybe(
    sync(cfg(not(feature = "async")), self = "PCA9546A",),
    async(feature = "async", keep_self)
)]
impl<I2C, E> PCA9546A<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Creates a new PCA9546A driver instance
    ///
    /// # Parameters
    ///
    /// * `i2c` - The I2C peripheral instance
    /// * `address` - The 7-bit I2C address of the PCA9546A device
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use pca9546a::{PCA9546A, get_address};
    /// # use embedded_hal_mock::eh1::i2c::Mock;
    /// # let i2c = Mock::new(&[]);
    ///
    /// // Using a calculated address
    /// let address = get_address(false, true, false); // 0x72
    /// let pca = PCA9546A::new(i2c, address);
    ///
    /// // Or using a direct address
    /// # let i2c = Mock::new(&[]);
    /// let pca = PCA9546A::new(i2c, 0x70);
    /// ```
    pub fn new(i2c: I2C, address: SevenBitAddress) -> Self {
        Self { i2c, address }
    }

    /// Sets the active channel on the PCA9546A
    ///
    /// This method switches the multiplexer to the specified channel. Only one channel
    /// can be active at a time with this driver. To disable all channels, use `Channel::None`.
    ///
    /// # Parameters
    ///
    /// * `ch` - The channel to activate
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Channel was successfully set
    /// * `Err(E)` - I2C communication error occurred
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use pca9546a::{PCA9546A, Channel};
    /// # use embedded_hal_mock::eh1::i2c::{Mock, Transaction};
    /// # let expectations = [Transaction::write(0x70, vec![0x01])];
    /// # let i2c = Mock::new(&expectations);
    /// # let mut pca = PCA9546A::new(i2c, 0x70);
    ///
    /// // Switch to channel 0
    /// # #[cfg(not(feature = "async"))]
    /// pca.set_channel(Channel::Ch0).unwrap();
    ///
    /// // Disable all channels
    /// # let expectations = [Transaction::write(0x70, vec![0x00])];
    /// # let i2c = Mock::new(&expectations);
    /// # let mut pca = PCA9546A::new(i2c, 0x70);
    /// # #[cfg(not(feature = "async"))]
    /// pca.set_channel(Channel::None).unwrap();
    /// ```
    pub async fn set_channel(&mut self, ch: Channel) -> Result<(), E> {
        self.i2c.write(self.address, &[ch as u8]).await
    }

    /// Reads the currently active channel from the PCA9546A
    ///
    /// This method queries the device to determine which channel is currently active.
    /// If the returned value doesn't match any known channel, `Channel::None` is returned.
    ///
    /// # Returns
    ///
    /// * `Ok(Channel)` - The currently active channel
    /// * `Err(E)` - I2C communication error occurred
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use pca9546a::{PCA9546A, Channel};
    /// # use embedded_hal_mock::eh1::i2c::{Mock, Transaction};
    /// # let expectations = [Transaction::read(0x70, vec![0x01])];
    /// # let i2c = Mock::new(&expectations);
    /// # let mut pca = PCA9546A::new(i2c, 0x70);
    ///
    /// // Read current channel
    /// # #[cfg(not(feature = "async"))]
    /// let current = pca.get_channel().unwrap();
    /// # #[cfg(not(feature = "async"))]
    /// assert_eq!(current, Channel::Ch0);
    /// ```
    pub async fn get_channel(&mut self) -> Result<Channel, E> {
        let mut buf = [0u8; 1];

        self.i2c.read(self.address, &mut buf).await?;

        Ok(Channel::try_from(buf[0]).unwrap_or(Channel::None))
    }
}

/// Calculates the I2C address based on the A0, A1, and A2 pin states
///
/// The PCA9546A's I2C address is determined by the state of three address pins:
/// A0, A1, and A2. Each pin can be connected to either GND (false) or VCC (true).
/// The base address is 0x70, and each pin adds a specific offset when high.
///
/// # Parameters
///
/// * `a2` - State of the A2 pin (false = GND, true = VCC)
/// * `a1` - State of the A1 pin (false = GND, true = VCC)
/// * `a0` - State of the A0 pin (false = GND, true = VCC)
///
/// # Returns
///
/// The calculated 7-bit I2C address (0x70-0x77)
///
/// # Address Table
///
/// | A2 | A1 | A0 | Address |
/// |----|----|----|---------|
/// | 0  | 0  | 0  | 0x70    |
/// | 0  | 0  | 1  | 0x71    |
/// | 0  | 1  | 0  | 0x72    |
/// | 0  | 1  | 1  | 0x73    |
/// | 1  | 0  | 0  | 0x74    |
/// | 1  | 0  | 1  | 0x75    |
/// | 1  | 1  | 0  | 0x76    |
/// | 1  | 1  | 1  | 0x77    |
///
/// # Examples
///
/// ```rust
/// use pca9546a::get_address;
///
/// // All pins to GND (default configuration)
/// let addr = get_address(false, false, false);
/// assert_eq!(addr, 0x70);
///
/// // A1 pin to VCC, others to GND
/// let addr = get_address(false, true, false);
/// assert_eq!(addr, 0x72);
///
/// // All pins to VCC
/// let addr = get_address(true, true, true);
/// assert_eq!(addr, 0x77);
/// ```
pub fn get_address(a2: bool, a1: bool, a0: bool) -> u8 {
    let mut base = 0x70;
    if a2 {
        base |= 0x04;
    }
    if a1 {
        base |= 0x02;
    }
    if a0 {
        base |= 0x01;
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    #[test]
    fn address() {
        let address = get_address(false, true, false);
        assert_eq!(address, 0b1110010);
    }

    #[test]
    fn address_all_combinations() {
        // Test all possible address combinations
        assert_eq!(get_address(false, false, false), 0x70);
        assert_eq!(get_address(false, false, true), 0x71);
        assert_eq!(get_address(false, true, false), 0x72);
        assert_eq!(get_address(false, true, true), 0x73);
        assert_eq!(get_address(true, false, false), 0x74);
        assert_eq!(get_address(true, false, true), 0x75);
        assert_eq!(get_address(true, true, false), 0x76);
        assert_eq!(get_address(true, true, true), 0x77);
    }

    #[test]
    fn channel_values() {
        // Test channel enum values
        assert_eq!(Channel::None as u8, 0x00);
        assert_eq!(Channel::Ch0 as u8, 0x01);
        assert_eq!(Channel::Ch1 as u8, 0x02);
        assert_eq!(Channel::Ch2 as u8, 0x04);
        assert_eq!(Channel::Ch3 as u8, 0x08);
    }

    #[test]
    fn channel_try_from() {
        // Test Channel::try_from conversion
        assert_eq!(Channel::try_from(0x00).unwrap(), Channel::None);
        assert_eq!(Channel::try_from(0x01).unwrap(), Channel::Ch0);
        assert_eq!(Channel::try_from(0x02).unwrap(), Channel::Ch1);
        assert_eq!(Channel::try_from(0x04).unwrap(), Channel::Ch2);
        assert_eq!(Channel::try_from(0x08).unwrap(), Channel::Ch3);

        // Test invalid values
        assert!(Channel::try_from(0x03).is_err());
        assert!(Channel::try_from(0xFF).is_err());
    }

    #[cfg(not(feature = "async"))]
    #[test]
    fn write() {
        let i2c_expectations = [Transaction::write(0x72, vec![0x01])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut devicer = PCA9546A::new(i2c.clone(), 0x72);

        devicer.set_channel(Channel::Ch0).unwrap();

        i2c.done();
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn write_async() {
        let i2c_expectations = [Transaction::write(0x72, vec![0x01])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut devicer = PCA9546A::new(i2c.clone(), 0x72);

        devicer.set_channel(Channel::Ch0).await.unwrap();

        i2c.done();
    }

    #[cfg(not(feature = "async"))]
    #[test]
    fn read() {
        let i2c_expectations = [Transaction::read(0x72, vec![0x01])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut devicer = PCA9546A::new(i2c.clone(), 0x72);

        let channel = devicer.get_channel().unwrap();

        println!("channel: {:?}", channel);

        assert!(matches!(channel, Channel::Ch0));
        i2c.done();
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn read_async() {
        let i2c_expectations = [Transaction::read(0x72, vec![0x01])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut devicer = PCA9546A::new(i2c.clone(), 0x72);

        let channel = devicer.get_channel().await.unwrap();

        println!("channel: {:?}", channel);

        assert!(matches!(channel, Channel::Ch0));
        i2c.done();
    }

    #[cfg(not(feature = "async"))]
    #[test]
    fn multiple_channel_switches() {
        let i2c_expectations = [
            Transaction::write(0x70, vec![0x01]), // Ch0
            Transaction::write(0x70, vec![0x02]), // Ch1
            Transaction::write(0x70, vec![0x04]), // Ch2
            Transaction::write(0x70, vec![0x08]), // Ch3
            Transaction::write(0x70, vec![0x00]), // None
        ];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut pca = PCA9546A::new(i2c.clone(), 0x70);

        // Test switching through all channels
        pca.set_channel(Channel::Ch0).unwrap();
        pca.set_channel(Channel::Ch1).unwrap();
        pca.set_channel(Channel::Ch2).unwrap();
        pca.set_channel(Channel::Ch3).unwrap();
        pca.set_channel(Channel::None).unwrap();

        i2c.done();
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn multiple_channel_switches_async() {
        let i2c_expectations = [
            Transaction::write(0x70, vec![0x01]), // Ch0
            Transaction::write(0x70, vec![0x02]), // Ch1
            Transaction::write(0x70, vec![0x04]), // Ch2
            Transaction::write(0x70, vec![0x08]), // Ch3
            Transaction::write(0x70, vec![0x00]), // None
        ];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut pca = PCA9546A::new(i2c.clone(), 0x70);

        // Test switching through all channels
        pca.set_channel(Channel::Ch0).await.unwrap();
        pca.set_channel(Channel::Ch1).await.unwrap();
        pca.set_channel(Channel::Ch2).await.unwrap();
        pca.set_channel(Channel::Ch3).await.unwrap();
        pca.set_channel(Channel::None).await.unwrap();

        i2c.done();
    }

    #[cfg(not(feature = "async"))]
    #[test]
    fn read_invalid_channel() {
        // Test reading an invalid channel value (should return Channel::None)
        let i2c_expectations = [Transaction::read(0x70, vec![0xFF])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut pca = PCA9546A::new(i2c.clone(), 0x70);

        let channel = pca.get_channel().unwrap();
        assert_eq!(channel, Channel::None);

        i2c.done();
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn read_invalid_channel_async() {
        // Test reading an invalid channel value (should return Channel::None)
        let i2c_expectations = [Transaction::read(0x70, vec![0xFF])];
        let mut i2c = Mock::new(&i2c_expectations);
        let mut pca = PCA9546A::new(i2c.clone(), 0x70);

        let channel = pca.get_channel().await.unwrap();
        assert_eq!(channel, Channel::None);

        i2c.done();
    }
}
