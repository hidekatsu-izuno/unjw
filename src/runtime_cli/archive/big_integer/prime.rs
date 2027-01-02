//! BigInteger randomness stays in the caller's Java Random. Each host step
//! consumes one virtual nextInt or nextBytes result and requests the next.
use super::*;
use std::sync::LazyLock;
use wasmtime::ensure;

const SIEVE_THRESHOLD: i32 = 95;
const SMALL_FACTORS: [u32; 12] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];

static SIEVE_PRIMES: LazyLock<Vec<usize>> = LazyLock::new(|| {
    let mut marked = vec![false; 2 * 150 * 64];
    let mut primes = Vec::new();
    for n in (3..marked.len()).step_by(2) {
        if !marked[n] {
            primes.push(n);
            for multiple in (n * n..marked.len()).step_by(2 * n) {
                marked[multiple] = true;
            }
        }
    }
    primes
});

struct Sieve {
    base: BigInt,
    marked: Vec<bool>,
    cursor: usize,
}

impl Sieve {
    fn new(mut base: BigInt, bits: i32) -> Result<Self> {
        base.set_bit(0, false);
        let mut marked = vec![false; (bits as usize / 20) * 64];
        for &prime in SIEVE_PRIMES.iter() {
            let mut offset = prime
                - (&base % prime as u32)
                    .to_usize()
                    .context("invalid sieve offset")?;
            if offset % 2 == 0 {
                offset += prime;
            }
            for index in (offset / 2..marked.len()).step_by(prime) {
                marked[index] = true;
            }
        }
        Ok(Self {
            base,
            marked,
            cursor: 0,
        })
    }

    fn next(&mut self, bits: i32) -> Result<Option<BigInt>> {
        loop {
            while self.cursor < self.marked.len() {
                let index = self.cursor;
                self.cursor += 1;
                if !self.marked[index] {
                    return Ok(Some(&self.base + (index * 2 + 1)));
                }
            }
            self.base += 2 * self.marked.len();
            if self.base.bits() != bits as u64 {
                return Ok(None);
            }
            *self = Self::new(self.base.clone(), bits)?;
        }
    }
}

struct Trial {
    candidate: BigInt,
    minus_one: BigInt,
    odd: BigInt,
    shifts: u64,
    remaining: i32,
}

impl Trial {
    fn new(candidate: BigInt, certainty: i32) -> Result<Self> {
        let max = match candidate.bits() {
            ..100 => 50,
            ..256 => 27,
            ..512 => 15,
            ..768 => 8,
            ..1024 => 4,
            _ => 2,
        };
        let minus_one = &candidate - 1u32;
        let shifts = minus_one
            .trailing_zeros()
            .context("invalid prime candidate")?;
        let odd = &minus_one >> shifts;
        Ok(Self {
            candidate,
            minus_one,
            odd,
            shifts,
            remaining: ((certainty.saturating_add(1)) / 2).clamp(0, max),
        })
    }

    fn accepts(&mut self, base: &BigInt) -> bool {
        if base.bits() <= 1 || base >= &self.candidate {
            return true; // rejection sampling, no round consumed
        }
        self.remaining -= 1;
        let mut z = base.modpow(&self.odd, &self.candidate);
        if z.is_one() || z == self.minus_one {
            return true;
        }
        for _ in 1..self.shifts {
            z = (&z * &z) % &self.candidate;
            if z == self.minus_one {
                return true;
            }
            if z.is_one() {
                break;
            }
        }
        false
    }

    // Independent rounds must not consume the caller's Java Random.
    fn independent(&mut self) -> Result<bool> {
        let bits = self.candidate.bits() as usize;
        let mut bytes = vec![0; bits.div_ceil(8)];
        self.remaining = if bits > 2048 { 128 } else { 64 };
        while self.remaining > 0 {
            crate::runtime_cli::entropy::rand_bytes(&mut bytes)?;
            bytes[0] &= 0xff >> ((8 - bits % 8) % 8);
            if !self.accepts(&BigInt::from_bytes_be(Sign::Plus, &bytes)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn probable_prime(n: &BigInt, certainty: i32) -> Result<bool> {
    if n.bits() < 2 {
        return Ok(false);
    }
    if n.is_even() {
        return Ok(n.bits() == 2);
    }
    for &p in SIEVE_PRIMES.iter().take(64) {
        if n < &BigInt::from(p * p) {
            return Ok(true);
        }
        if (n % p as u32).is_zero() {
            return Ok(false);
        }
    }
    Trial::new(n.clone(), certainty)?.independent()
}

struct Generation {
    bits: i32,
    certainty: i32,
    prime: bool,
    words: Vec<u8>,
    sieve: Option<Sieve>,
    trial: Option<Trial>,
}

fn magnitude(mut bytes: Vec<u8>, bits: i32) -> Result<BigInt> {
    ensure!(
        bytes.len() == (bits as usize).div_ceil(8),
        "wrong random byte count"
    );
    if let Some(first) = bytes.first_mut() {
        *first &= 0xff >> ((8 - bits % 8) % 8);
    }
    Ok(BigInt::from_bytes_be(Sign::Plus, &bytes))
}

impl Generation {
    fn request(&self) -> i32 {
        if let Some(trial) = &self.trial {
            trial.candidate.bits().div_ceil(8) as i32
        } else if self.prime && self.bits < SIEVE_THRESHOLD {
            op::RANDOM_WORD
        } else {
            ((self.bits as u32 + 7) / 8) as i32
        }
    }

    fn advance(&mut self, word: i32, bytes: Vec<u8>) -> Result<Option<BigInt>> {
        let mut small = None;
        if !self.prime {
            return magnitude(bytes, self.bits).map(Some);
        }
        if let Some(trial) = &mut self.trial {
            let base = magnitude(bytes, trial.candidate.bits() as i32)?;
            if !trial.accepts(&base) {
                self.trial = None;
            }
        } else if self.bits < SIEVE_THRESHOLD {
            self.words.extend(word.to_be_bytes());
            let length = (self.bits as usize).div_ceil(32) * 4;
            if self.words.len() < length {
                return Ok(None);
            }
            let mut n = BigInt::from_bytes_be(Sign::Plus, &self.words);
            self.words.clear();
            n &= (BigInt::one() << self.bits as u32) - 1u32;
            n.set_bit((self.bits - 1) as u64, true);
            if self.bits > 2 {
                n.set_bit(0, true);
            }
            if self.bits < 4 {
                return Ok(Some(n));
            }
            if self.bits > 6 {
                for factor in SMALL_FACTORS {
                    if (&n % factor).is_zero() {
                        return Ok(None);
                    }
                }
            }
            small = Some(n);
        } else {
            let mut n = magnitude(bytes, self.bits)?;
            n.set_bit((self.bits - 1) as u64, true);
            self.sieve = Some(Sieve::new(n, self.bits)?);
        }
        loop {
            if self.trial.is_none() {
                let candidate = if let Some(n) = small.take() {
                    n
                } else if let Some(sieve) = &mut self.sieve {
                    let Some(n) = sieve.next(self.bits)? else {
                        self.sieve = None;
                        return Ok(None);
                    };
                    n
                } else {
                    return Ok(None);
                };
                self.trial = Some(Trial::new(candidate, self.certainty)?);
            }
            let Some(trial) = self.trial.as_mut() else {
                return Ok(None);
            };
            if trial.remaining != 0 {
                return Ok(None);
            }
            if trial.candidate.bits() >= 100 && !trial.independent()? {
                self.trial = None;
                continue;
            }
            let trial = self.trial.take().context("missing prime candidate")?;
            if trial.candidate.bits() as i32 != self.bits {
                self.sieve = None;
                return Ok(None);
            }
            return Ok(Some(trial.candidate));
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerRandom.name(),
        |mut caller: Caller<'_, T>,
         state: Option<Handle>,
         input: Option<GuestArray>,
         word: i32,
         bits: i32,
         certainty: i32,
         prime: i32|
         -> Result<(Handle, i32)> {
            let Some(state) = state else {
                ensure!(
                    bits >= 0 && (prime == 0 || (2..=500_000_001).contains(&bits)),
                    "invalid bit count"
                );
                if bits == 0 {
                    return Ok((ExternRef::new(&mut caller, BigInt::ZERO)?, 0));
                }
                let generation = Generation {
                    bits,
                    certainty,
                    prime: prime != 0,
                    words: Vec::new(),
                    sieve: None,
                    trial: None,
                };
                let request = generation.request();
                return Ok((ExternRef::new(&mut caller, generation)?, request));
            };
            let bytes = if let Some(input) = input {
                let len = input.len(&caller)?;
                input.with_i8_range(&mut caller, 0, len as usize, |bytes| bytes.to_vec())?
            } else {
                Vec::new()
            };
            let generator = state
                .data_mut(&mut caller)?
                .and_then(|v| v.downcast_mut::<Generation>())
                .context("invalid random integer state")?;
            if let Some(value) = generator.advance(word, bytes)? {
                return Ok((ExternRef::new(&mut caller, value)?, 0));
            }
            let request = generator.request();
            Ok((state, request))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerPrime.name(),
        |mut caller: Caller<'_, T>,
         input: Handle,
         certainty: i32,
         next: i32|
         -> Result<(Handle, i32)> {
            if next == 0 && certainty <= 0 {
                return Ok((input, 1));
            }
            let mut n = value(&caller, &input)?.clone();
            if next != 0 && n.is_negative() {
                return Ok((input, -1));
            }
            if n.bits() > 500_000_001 {
                return Ok((input, -2));
            }
            if next == 0 {
                return Ok((input, i32::from(probable_prime(&n.abs(), certainty)?)));
            }
            if n.bits() < 2 {
                n = BigInt::from(2);
            } else {
                n += if n.is_odd() { 2 } else { 1 };
                while !probable_prime(&n, 128)? {
                    n += 2;
                }
            }
            Ok((ExternRef::new(&mut caller, n)?, 1))
        },
    )?;
    Ok(())
}
