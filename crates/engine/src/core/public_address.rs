//! Which addresses are on the public internet. An address from outside may lead to no other: not to this PC, not to the
//! home network, not to the inside of a cloud.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// First address and length of each block that is no public one. From IANA's two special-purpose lists: everything that
/// is not "globally reachable", plus multicast and the ways to put an IPv4 address inside an IPv6 one.
const BLOCKS_V4: [([u8; 4], u32); 15] = [
    ([0, 0, 0, 0], 8),
    ([10, 0, 0, 0], 8),
    ([100, 64, 0, 0], 10),
    ([127, 0, 0, 0], 8),
    ([169, 254, 0, 0], 16),
    ([172, 16, 0, 0], 12),
    ([192, 0, 0, 0], 24),
    ([192, 0, 2, 0], 24),
    ([192, 88, 99, 0], 24),
    ([192, 168, 0, 0], 16),
    ([198, 18, 0, 0], 15),
    ([198, 51, 100, 0], 24),
    ([203, 0, 113, 0], 24),
    ([224, 0, 0, 0], 4),
    ([240, 0, 0, 0], 4),
];
const BLOCKS_V6: [([u16; 8], u32); 13] = [
    ([0, 0, 0, 0, 0, 0, 0, 0], 96), // unspecified, this PC, and old forms of IPv4
    ([0x64, 0xff9b, 1, 0, 0, 0, 0, 0], 48),
    ([0x100, 0, 0, 0, 0, 0, 0, 0], 64),
    ([0x100, 0, 0, 1, 0, 0, 0, 0], 64),
    ([0x2001, 0, 0, 0, 0, 0, 0, 0], 23),
    ([0x2001, 0xdb8, 0, 0, 0, 0, 0, 0], 32),
    ([0x2002, 0, 0, 0, 0, 0, 0, 0], 16),
    ([0x3fff, 0, 0, 0, 0, 0, 0, 0], 20),
    ([0x5f00, 0, 0, 0, 0, 0, 0, 0], 16),
    ([0xfc00, 0, 0, 0, 0, 0, 0, 0], 7),
    ([0xfe80, 0, 0, 0, 0, 0, 0, 0], 10),
    ([0xfec0, 0, 0, 0, 0, 0, 0, 0], 10),
    ([0xff00, 0, 0, 0, 0, 0, 0, 0], 8),
];

pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => match address.octets() {
            // `::ffff:10.0.0.1` is 10.0.0.1. A network with only IPv6 writes it as `64:ff9b::10.0.0.1`.
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, a, b, c, d]
            | [0, 0x64, 0xff, 0x9b, 0, 0, 0, 0, 0, 0, 0, 0, a, b, c, d] => {
                is_public_v4(Ipv4Addr::new(a, b, c, d))
            }
            _ => is_public_v6(address),
        },
    }
}

fn is_public_v4(address: Ipv4Addr) -> bool {
    !BLOCKS_V4.iter().any(|&(first, length)| {
        let difference = address.to_bits() ^ Ipv4Addr::from(first).to_bits();
        difference.leading_zeros() >= length
    })
}

fn is_public_v6(address: Ipv6Addr) -> bool {
    !BLOCKS_V6.iter().any(|&(first, length)| {
        let difference = address.to_bits() ^ Ipv6Addr::from(first).to_bits();
        difference.leading_zeros() >= length
    })
}
