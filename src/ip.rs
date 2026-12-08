use crate::random::get_random_bytes;
use std::collections::HashSet;
use std::net::IpAddr;

pub fn get_my_local_ips() -> HashSet<IpAddr>{
    HashSet::from_iter(
        local_ip_address::list_afinet_netifas().unwrap_or(Vec::new()).into_iter().map(|(_,x)| x)
    )
}

//copied from 1.100.1, remove when stable
pub trait GlobalIP{
    fn _is_global(&self) -> bool;
    fn get_random_global<const N: usize>() -> Self where Self: From<[u8;N]>{
        let mut ip;
        loop {
            ip = Self::from(get_random_bytes());
            if ip._is_global() { return ip }
        }
    }
}

pub mod v4{
    use crate::ip::GlobalIP;
    use std::net::Ipv4Addr;

    impl GlobalIP for Ipv4Addr {
        fn _is_global(&self) -> bool {
            !(self.octets()[0] == 0 // "This network"
                || self.is_private()
                || is_shared(self)
                || self.is_loopback()
                || self.is_link_local()
                // addresses reserved for future protocols (`192.0.0.0/24`)
                // .9 and .10 are documented as globally reachable so they're excluded
                || (
                self.octets()[0] == 192 && self.octets()[1] == 0 && self.octets()[2] == 0
                    && self.octets()[3] != 9 && self.octets()[3] != 10
            )
                || self.is_documentation()
                || is_benchmarking(self)
                || is_reserved(self)
                || self.is_broadcast())
        }
    }

    const fn is_shared(ip: &Ipv4Addr) -> bool {
        ip.octets()[0] == 100 && (ip.octets()[1] & 0b1100_0000 == 0b0100_0000)
    }

    const fn is_benchmarking(ip: &Ipv4Addr) -> bool {
        ip.octets()[0] == 198 && (ip.octets()[1] & 0xfe) == 18
    }

    const fn is_reserved(ip: &Ipv4Addr) -> bool {
        ip.octets()[0] & 240 == 240 && !ip.is_broadcast()
    }
}

pub mod v6{
    use crate::ip::{GlobalIP, get_my_local_ips};
    use std::collections::HashSet;
    use std::net::{IpAddr, Ipv6Addr, SocketAddrV6};
    impl GlobalIP for Ipv6Addr {
        fn _is_global(&self) -> bool {
            !(self.is_unspecified()
                || self.is_loopback()
                // IPv4-mapped Address (`::ffff:0:0/96`)
                || matches!(self.segments(), [0, 0, 0, 0, 0, 0xffff, _, _])
                // IPv4-IPv6 Translat. (`64:ff9b:1::/48`)
                || matches!(self.segments(), [0x64, 0xff9b, 1, _, _, _, _, _])
                // Discard-Only Address Block (`100::/64`)
                || matches!(self.segments(), [0x100, 0, 0, 0, _, _, _, _])
                // IETF Protocol Assignments (`2001::/23`)
                || (matches!(self.segments(), [0x2001, b, _, _, _, _, _, _] if b < 0x200)
                && !(
                // Port Control Protocol Anycast (`2001:1::1`)
                u128::from_be_bytes(self.octets()) == 0x2001_0001_0000_0000_0000_0000_0000_0001
                    // Traversal Using Relays around NAT Anycast (`2001:1::2`)
                    || u128::from_be_bytes(self.octets()) == 0x2001_0001_0000_0000_0000_0000_0000_0002
                    // AMT (`2001:3::/32`)
                    || matches!(self.segments(), [0x2001, 3, _, _, _, _, _, _])
                    // AS112-v6 (`2001:4:112::/48`)
                    || matches!(self.segments(), [0x2001, 4, 0x112, _, _, _, _, _])
                    // ORCHIDv2 (`2001:20::/28`)
                    // Drone Remote ID Protocol Entity Tags (DETs) Prefix (`2001:30::/28`)`
                    || matches!(self.segments(), [0x2001, b, _, _, _, _, _, _] if b >= 0x20 && b <= 0x3F)
            ))
                // 6to4 (`2002::/16`) – it's not explicitly documented as globally reachable,
                // IANA says N/A.
                || matches!(self.segments(), [0x2002, _, _, _, _, _, _, _])
                || is_documentation(self)
                // Segment Routing (SRv6) SIDs (`5f00::/16`)
                || matches!(self.segments(), [0x5f00, ..])
                || self.is_unique_local()
                || self.is_unicast_link_local())
        }
    }

    const fn is_documentation(ip: &Ipv6Addr) -> bool {
        matches!(ip.segments(), [0x2001, 0xdb8, ..] | [0x3fff, 0..=0x0fff, ..])
    }

    pub const fn ipv6_addr_from_ip_port(ip: Ipv6Addr, port: u16) -> SocketAddrV6{
        SocketAddrV6::new(ip, port, 0, 0)
    }

    pub fn get_my_global_ipv6_addrs() -> HashSet<Ipv6Addr>{
        let mut ips = HashSet::new();
        for ip in get_my_local_ips(){
            match ip{
                IpAddr::V6(v6) => if v6._is_global() {_ = ips.insert(v6)},
                IpAddr::V4(_) => ()
            }
        }
        ips
    }
}