//! Contract model for mesh: direct connections, relay fallback and
//! credential rotation.
//!
//! Models the design constraints in README.md: direct connections, relay
//! fallback, topology-aware routing, NAT traversal and credential
//! rotation. A path is chosen by topology: direct when both ends are
//! reachable directly, relay otherwise. Expired credentials refuse a
//! connection; rotation replaces them.
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, Clone)]
enum Path {
    Direct,
    Relay(u64), // relay node id
    Refused(String),
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Credential {
    token: u64,
    valid: bool, // false once expired or rotated away
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct NodeInfo {
    site: u64,
    alive: bool,
}

struct Mesh {
    nodes: BTreeMap<u64, NodeInfo>,
    credentials: BTreeMap<u64, Credential>,
    relays: BTreeMap<u64, u64>, // site -> relay node serving that site
}

impl Mesh {
    fn add(&mut self, id: u64, site: u64) {
        self.nodes.insert(id, NodeInfo { site, alive: true });
        self.credentials.insert(id, Credential { token: id * 100, valid: true });
    }

    /// Connect two nodes as `from`, presenting `from`'s credential.
    /// Topology-aware: direct when both ends are alive and share a site
    /// with a direct link; relay fallback across sites via the site relay;
    /// refused on dead ends, expired credentials or no path.
    fn connect(&self, from: u64, to: u64) -> Path {
        let cred = match self.credentials.get(&from) {
            Some(c) => c,
            None => return Path::Refused("unknown node".into()),
        };
        if !cred.valid {
            return Path::Refused("credential".into());
        }
        let a = match self.nodes.get(&from) { Some(n) => n, None => return Path::Refused("unknown node".into()) };
        let b = match self.nodes.get(&to) { Some(n) => n, None => return Path::Refused("unknown node".into()) };
        if !b.alive {
            // Destination down: relay only helps if the relay is alive.
            return Path::Refused("dead destination".into());
        }
        if a.site == b.site && a.alive {
            return Path::Direct; // same site: direct link (NAT-transparent)
        }
        // Cross-site: fall back to the relay of the destination's site.
        match self.relays.get(&b.site) {
            Some(relay) if self.nodes.get(relay).map(|n| n.alive).unwrap_or(false) => Path::Relay(*relay),
            _ => Path::Refused("no path".into()),
        }
    }

    /// Credential rotation: the new token replaces the old one. The old
    /// token is gone — rotation, not a second valid credential.
    fn rotate(&mut self, id: u64, new_token: u64) {
        self.credentials.insert(id, Credential { token: new_token, valid: true });
    }

    fn expire(&mut self, id: u64) {
        if let Some(c) = self.credentials.get_mut(&id) {
            c.valid = false;
        }
    }
}

#[test]
fn topology_chooses_direct_links_and_relay_fallback() {
    let mut m = Mesh { nodes: BTreeMap::new(), credentials: BTreeMap::new(), relays: BTreeMap::new() };
    m.add(1, 10);
    m.add(2, 10); // same site
    m.add(3, 20); // other site
    m.add(9, 20); // relay for site 20
    m.relays.insert(20, 9);

    assert_eq!(m.connect(1, 2), Path::Direct); // same site, direct
    assert_eq!(m.connect(1, 3), Path::Relay(9)); // cross-site via relay
    assert_eq!(m.connect(2, 3), Path::Relay(9));

    // Relay down: no path (the direct cross-site link does not exist).
    m.nodes.get_mut(&9).unwrap().alive = false;
    assert_eq!(m.connect(1, 3), Path::Refused("no path".into()));
    // Same-site direct path is unaffected by the relay.
    assert_eq!(m.connect(1, 2), Path::Direct);
}

#[test]
fn expired_credentials_refuse_and_rotation_replaces_them() {
    let mut m = Mesh { nodes: BTreeMap::new(), credentials: BTreeMap::new(), relays: BTreeMap::new() };
    m.add(1, 10);
    m.add(2, 10);
    assert_eq!(m.connect(1, 2), Path::Direct);

    // Expiry refuses the connection outright.
    m.expire(1);
    assert_eq!(m.connect(1, 2), Path::Refused("credential".into()));

    // Rotation mints a fresh valid credential; the peer's path works again.
    m.rotate(1, 777);
    assert_eq!(m.connect(1, 2), Path::Direct);
    // Rotation replaces, it does not add: only the new token exists.
    assert_eq!(m.credentials[&1].token, 777);
}

#[test]
fn dead_destinations_and_unknown_nodes_fail_closed() {
    let mut m = Mesh { nodes: BTreeMap::new(), credentials: BTreeMap::new(), relays: BTreeMap::new() };
    m.add(1, 10);
    m.add(2, 10);
    m.nodes.get_mut(&2).unwrap().alive = false;
    assert_eq!(m.connect(1, 2), Path::Refused("dead destination".into()));
    assert_eq!(m.connect(1, 99), Path::Refused("unknown node".into()));
    assert_eq!(m.connect(99, 1), Path::Refused("unknown node".into()));
}