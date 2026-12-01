//! The address space a program runs in: pages mapped on purpose, so a stray pointer stops the run
//! instead of reading zeros.

use std::collections::BTreeMap;

const PAGE_SIZE: u64 = 4096;

/// Most memory a program may have mapped, in pages: 64 MiB.
const MAX_PAGES: usize = 16 * 1024;

type Page = Box<[u8; PAGE_SIZE as usize]>;

/// An access to an address no page holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmapped {
    pub address: u64,
}

/// Mapping more would pass [`MAX_PAGES`], or the range wraps past the top of the address space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutOfMemory;

#[derive(Default)]
pub struct Memory {
    pages: BTreeMap<u64, Page>,
}

impl Memory {
    /// Maps the pages under `len` bytes from `start`, zeroed; pages already mapped keep their
    /// bytes.
    pub fn map(&mut self, start: u64, len: u64) -> Result<(), OutOfMemory> {
        if len == 0 {
            return Ok(());
        }
        let last = start.checked_add(len - 1).ok_or(OutOfMemory)?;
        let pages = start / PAGE_SIZE..=last / PAGE_SIZE;
        if pages.end() - pages.start() >= MAX_PAGES as u64 {
            return Err(OutOfMemory);
        }
        let new = pages
            .clone()
            .filter(|page| !self.pages.contains_key(page))
            .count();
        if self.pages.len() + new > MAX_PAGES {
            return Err(OutOfMemory);
        }
        for page in pages {
            self.pages
                .entry(page)
                .or_insert_with(|| Box::new([0; PAGE_SIZE as usize]));
        }
        Ok(())
    }

    pub fn read(&self, address: u64, out: &mut [u8]) -> Result<(), Unmapped> {
        let read = self.fetch(address, out);
        if read == out.len() {
            Ok(())
        } else {
            Err(Unmapped {
                address: address.wrapping_add(read as u64),
            })
        }
    }

    pub fn write(&mut self, address: u64, bytes: &[u8]) -> Result<(), Unmapped> {
        let mut done = 0;
        while done < bytes.len() {
            let at = address.wrapping_add(done as u64);
            let page = self
                .pages
                .get_mut(&(at / PAGE_SIZE))
                .ok_or(Unmapped { address: at })?;
            let offset = (at % PAGE_SIZE) as usize;
            let take = (bytes.len() - done).min(page.len() - offset);
            page[offset..offset + take].copy_from_slice(&bytes[done..done + take]);
            done += take;
        }
        Ok(())
    }

    /// The little-endian number of `size` bytes (1 to 8) at `address`.
    pub fn read_uint(&self, address: u64, size: usize) -> Result<u64, Unmapped> {
        let mut bytes = [0; 8];
        self.read(address, &mut bytes[..size])?;
        Ok(u64::from_le_bytes(bytes))
    }

    /// Writes the low `size` bytes (1 to 8) of `value` at `address`, little-endian.
    pub fn write_uint(&mut self, address: u64, size: usize, value: u64) -> Result<(), Unmapped> {
        self.write(address, &value.to_le_bytes()[..size])
    }

    /// As many bytes from `address` as fit in `out` before an unmapped page, and how many.
    pub fn fetch(&self, address: u64, out: &mut [u8]) -> usize {
        let mut done = 0;
        while done < out.len() {
            let at = address.wrapping_add(done as u64);
            let Some(page) = self.pages.get(&(at / PAGE_SIZE)) else {
                break;
            };
            let offset = (at % PAGE_SIZE) as usize;
            let take = (out.len() - done).min(page.len() - offset);
            out[done..done + take].copy_from_slice(&page[offset..offset + take]);
            done += take;
        }
        done
    }
}

/// `address` rounded up to a page boundary.
pub const fn page_end(address: u64) -> u64 {
    address.div_ceil(PAGE_SIZE).saturating_mul(PAGE_SIZE)
}

#[cfg(test)]
mod tests;
