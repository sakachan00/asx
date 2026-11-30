// Reader & Parser

use crate::errors::ParseError;

#[derive(Clone, Copy, Debug)]
pub struct ByteReader<'a> {
    data: &'a [u8],
}

impl<'a> ByteReader<'a> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn bytes() -> Result<&'a [u8], ParseError> {
        todo!()
    }

    pub fn u8() -> Result<u8, ParseError> {
        todo!()
    }

    pub fn u16() -> Result<u16, ParseError> {
        todo!()
    }

    pub fn u16_le() -> Result<u16, ParseError> {
        todo!()
    }

    pub fn u32_le() -> Result<u32, ParseError> {
        todo!()
    }

    pub fn u32_be() -> Result<u32, ParseError> {
        todo!()
    }

    pub fn u64_le() -> Result<u64, ParseError> {
        todo!()
    }

    pub fn u64_be() -> Result<u64, ParseError> {
        todo!()
    }

}

// fn parse()

// fn parse_pe()

// fn parse_elf()

// fn parse_
