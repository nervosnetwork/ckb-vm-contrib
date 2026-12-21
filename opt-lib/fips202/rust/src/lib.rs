//! Rust bindings for SHAKE128, SHAKE256, SHA3-256, SHA3-512 and Ethereum Keccak-256 on CKB-VM.

#![no_std]

pub const SHAKE128_RATE: usize = 168;
pub const SHAKE256_RATE: usize = 136;
pub const SHA3_256_RATE: usize = 136;
pub const SHA3_512_RATE: usize = 72;
/// Number of input bytes per Keccak-256 block.
pub const KECCAK_256_RATE: usize = 136;

mod ffi {
    use core::ffi::c_uchar;

    extern "C" {
        pub fn shake128_squeezeblocks(output: *mut c_uchar, nblocks: usize, s: *mut u64);
        pub fn shake128_inc_absorb(s_inc: *mut u64, input: *const c_uchar, inlen: usize);
        pub fn shake128_inc_finalize(s_inc: *mut u64);
        pub fn shake128_inc_squeeze(output: *mut c_uchar, outlen: usize, s_inc: *mut u64);

        pub fn shake256_squeezeblocks(output: *mut c_uchar, nblocks: usize, s: *mut u64);
        pub fn shake256_inc_absorb(s_inc: *mut u64, input: *const c_uchar, inlen: usize);
        pub fn shake256_inc_finalize(s_inc: *mut u64);
        pub fn shake256_inc_squeeze(output: *mut c_uchar, outlen: usize, s_inc: *mut u64);

        pub fn sha3_256_inc_absorb(s_inc: *mut u64, input: *const c_uchar, inlen: usize);
        pub fn sha3_256_inc_finalize(output: *mut c_uchar, s_inc: *mut u64);

        pub fn sha3_512_inc_absorb(s_inc: *mut u64, input: *const c_uchar, inlen: usize);
        pub fn sha3_512_inc_finalize(output: *mut c_uchar, s_inc: *mut u64);

        pub fn keccak_256_inc_absorb(s_inc: *mut u64, input: *const c_uchar, inlen: usize);
        pub fn keccak_256_inc_finalize(output: *mut c_uchar, s_inc: *mut u64);
    }
}

/// SHAKE128 hasher.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Shake128 {
    state: [u64; 26],
}

impl Shake128 {
    /// Creates a new SHAKE128 hasher instance.
    #[inline]
    pub fn new() -> Self {
        Default::default()
    }

    /// Absorbs input bytes into the hasher state.
    pub fn absorb(&mut self, data: &[u8]) {
        unsafe {
            ffi::shake128_inc_absorb(self.state.as_mut_ptr(), data.as_ptr(), data.len());
        }
    }

    /// Updates the hasher with more input bytes. Equivalent to calling `absorb()`.
    pub fn update(&mut self, data: &[u8]) {
        self.absorb(data);
    }

    /// Finalizes the absorb phase, preparing the state for squeezing.
    pub fn finalize(&mut self) {
        unsafe {
            ffi::shake128_inc_finalize(self.state.as_mut_ptr());
        }
    }

    /// Squeezes bytes from the finalized state.
    pub fn squeeze(&mut self, output: &mut [u8]) {
        unsafe {
            ffi::shake128_inc_squeeze(output.as_mut_ptr(), output.len(), self.state.as_mut_ptr());
        }
    }

    /// Squeezes full SHAKE128 blocks from the finalized state. Output length must be a multiple
    /// of SHAKE128_RATE (168 bytes). Must not be called after squeeze().
    pub fn squeeze_blocks(&mut self, output: &mut [u8]) {
        debug_assert_eq!(output.len() % SHAKE128_RATE, 0);
        debug_assert_eq!(self.state[25], 0);
        unsafe {
            ffi::shake128_squeezeblocks(output.as_mut_ptr(), output.len() / SHAKE128_RATE, self.state.as_mut_ptr());
        }
    }
}

/// SHAKE256 hasher.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Shake256 {
    state: [u64; 26],
}

impl Shake256 {
    /// Creates a new SHAKE256 hasher instance.
    #[inline]
    pub fn new() -> Self {
        Default::default()
    }

    /// Absorbs input bytes into the hasher state.
    pub fn absorb(&mut self, data: &[u8]) {
        unsafe {
            ffi::shake256_inc_absorb(self.state.as_mut_ptr(), data.as_ptr(), data.len());
        }
    }

    /// Updates the hasher with more input bytes. Equivalent to calling `absorb()`.
    pub fn update(&mut self, data: &[u8]) {
        self.absorb(data);
    }

    /// Finalizes the absorb phase, preparing the state for squeezing.
    pub fn finalize(&mut self) {
        unsafe {
            ffi::shake256_inc_finalize(self.state.as_mut_ptr());
        }
    }

    /// Squeezes bytes from the finalized state.
    pub fn squeeze(&mut self, output: &mut [u8]) {
        unsafe {
            ffi::shake256_inc_squeeze(output.as_mut_ptr(), output.len(), self.state.as_mut_ptr());
        }
    }

    /// Squeezes full SHAKE256 blocks from the finalized state. Output length must be a multiple
    /// of SHAKE256_RATE (136 bytes). Must not be called after squeeze().
    pub fn squeeze_blocks(&mut self, output: &mut [u8]) {
        debug_assert_eq!(output.len() % SHAKE256_RATE, 0);
        debug_assert_eq!(self.state[25], 0);
        unsafe {
            ffi::shake256_squeezeblocks(output.as_mut_ptr(), output.len() / SHAKE256_RATE, self.state.as_mut_ptr());
        }
    }
}

/// SHA3-256 hasher.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sha3_256 {
    state: [u64; 26],
}

impl Sha3_256 {
    /// Creates a new SHA3-256 hasher instance.
    #[inline]
    pub fn new() -> Self {
        Default::default()
    }

    /// Updates input bytes into the hasher state.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            ffi::sha3_256_inc_absorb(self.state.as_mut_ptr(), data.as_ptr(), data.len());
        }
    }

    /// Finalizes the hash and writes the 32-byte digest to `output`.
    pub fn finalize(mut self, output: &mut [u8; 32]) {
        unsafe {
            ffi::sha3_256_inc_finalize(output.as_mut_ptr(), self.state.as_mut_ptr());
        }
    }
}

/// SHA3-512 hasher.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sha3_512 {
    state: [u64; 26],
}

impl Sha3_512 {
    /// Creates a new SHA3-512 hasher instance.
    #[inline]
    pub fn new() -> Self {
        Default::default()
    }

    /// Updates input bytes into the hasher state.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            ffi::sha3_512_inc_absorb(self.state.as_mut_ptr(), data.as_ptr(), data.len());
        }
    }

    /// Finalizes the hash and writes the 64-byte digest to `output`.
    pub fn finalize(mut self, output: &mut [u8; 64]) {
        unsafe {
            ffi::sha3_512_inc_finalize(output.as_mut_ptr(), self.state.as_mut_ptr());
        }
    }
}

/// Ethereum Keccak-256 hasher. Uses the original Keccak padding, which differs from [`Sha3_256`].
///
/// ```
/// use ckb_opt_fips202::Keccak256;
///
/// let mut hasher = Keccak256::new();
/// hasher.update(b"transfer(address,uint256)");
/// let mut digest = [0u8; 32];
/// hasher.finalize(&mut digest);
/// assert_eq!(&digest[..4], &[0xa9, 0x05, 0x9c, 0xbb]);
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Keccak256 {
    state: [u64; 26],
}

impl Keccak256 {
    /// Creates a new Keccak-256 hasher.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Absorbs more input bytes.
    pub fn update(&mut self, data: &[u8]) {
        // SAFETY: The zero-initialized 26-word state matches the C layout and data is valid for its length.
        unsafe {
            ffi::keccak_256_inc_absorb(self.state.as_mut_ptr(), data.as_ptr(), data.len());
        }
    }

    /// Finalizes the hash and writes the 32-byte digest to `output`.
    pub fn finalize(mut self, output: &mut [u8; 32]) {
        // SAFETY: The state is initialized and the output holds exactly 32 writable bytes.
        unsafe {
            ffi::keccak_256_inc_finalize(output.as_mut_ptr(), self.state.as_mut_ptr());
        }
    }
}
