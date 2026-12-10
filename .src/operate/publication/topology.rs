//! Header section 8's topology values as they cross: what a drawn thing is,
//! where a fact came from, what a line means and how its ends are related,
//! and the band and column a thing stands in on the map. The word a
//! publication writes for each and the name a person reads it by are
//! `observe::topology`'s, asked for through the topology entrypoints.

/// Header section 8, `XmipTopologyKind`, as it crosses.
pub mod kind {
    /// `XMIP_TOPOLOGY_COMPUTER`: a computer, written `computer`; a word no kind is called
    /// reads as it.
    pub const COMPUTER: i32 = 0;
    /// `XMIP_TOPOLOGY_SERVER`: a server, written `server`.
    pub const SERVER: i32 = 1;
    /// `XMIP_TOPOLOGY_VIRTUAL_MACHINE`: a virtual machine, written `virtual-machine`.
    pub const VIRTUAL_MACHINE: i32 = 2;
    /// `XMIP_TOPOLOGY_GATEWAY`: a gateway, written `gateway`.
    pub const GATEWAY: i32 = 3;
    /// `XMIP_TOPOLOGY_APPLIANCE`: an appliance, written `appliance`.
    pub const APPLIANCE: i32 = 4;
    /// `XMIP_TOPOLOGY_SERVICE`: a service, written `service`.
    pub const SERVICE: i32 = 5;
    /// `XMIP_TOPOLOGY_PROCESS`: a process, written `process`.
    pub const PROCESS: i32 = 6;
    /// `XMIP_TOPOLOGY_INTERFACE`: an interface, written `interface`.
    pub const INTERFACE: i32 = 7;
    /// `XMIP_TOPOLOGY_PORT`: a port, written `port`.
    pub const PORT: i32 = 8;
    /// `XMIP_TOPOLOGY_PROTOCOL`: a protocol, written `protocol`.
    pub const PROTOCOL: i32 = 9;
    /// `XMIP_TOPOLOGY_LOCATION`: a location, written `location`.
    pub const LOCATION: i32 = 10;
    /// `XMIP_TOPOLOGY_CLUSTER`: a Xmip cluster, the root its nodes hang under.
    pub const CLUSTER: i32 = 11;
    /// `XMIP_TOPOLOGY_NODE`: one Xmip node of a cluster.
    pub const NODE: i32 = 12;
    /// `XMIP_TOPOLOGY_STAGE`: a stage of the message path on a node.
    pub const STAGE: i32 = 13;
    /// `XMIP_TOPOLOGY_ENDPOINT`: a receiving or sending endpoint of a stage, one per
    /// transport.
    pub const ENDPOINT: i32 = 14;
    /// `XMIP_TOPOLOGY_PARTY`: a Party outside the cluster, one that sends into a Receive
    /// Location or one a Send Location delivers to.
    pub const PARTY: i32 = 15;
}

/// Header section 8, `XmipTopologyOrigin`, as it crosses.
pub mod origin {
    /// `XMIP_ORIGIN_CONFIGURED`: declared by configuration, not observed in the current
    /// window.
    pub const CONFIGURED: i32 = 0;
    /// `XMIP_ORIGIN_OBSERVED`: observed at runtime, not in the loaded configuration.
    pub const OBSERVED: i32 = 1;
    /// `XMIP_ORIGIN_BOTH`: configured and observed; a word no origin is called reads as it.
    pub const BOTH: i32 = 2;
}

/// Header section 8, `XmipCommunicationPattern`, as it crosses.
pub mod pattern {
    /// `XMIP_PATTERN_REQUEST_RESPONSE`: a request followed by its correlated response.
    pub const REQUEST_RESPONSE: i32 = 0;
    /// `XMIP_PATTERN_SEND_RECEIVE`: one payload sent to a distinct receive or completion
    /// event; a word no pattern is called reads as it.
    pub const SEND_RECEIVE: i32 = 1;
    /// `XMIP_PATTERN_PUBLISH_CONSUME`: a producer publishes to an intermediary, and a
    /// consumer takes it from there later.
    pub const PUBLISH_CONSUME: i32 = 2;
    /// `XMIP_PATTERN_STREAMING`: a sustained flow of data from a producer to a consumer.
    pub const STREAMING: i32 = 3;
    /// `XMIP_PATTERN_FIRE_AND_FORGET`: a one-way send that expects no reply.
    pub const FIRE_AND_FORGET: i32 = 4;
    /// `XMIP_PATTERN_SESSION`: independent messages in either direction over one
    /// persistent connection.
    pub const SESSION: i32 = 5;
    /// `XMIP_PATTERN_RETRY`: a delivery that failed, followed by one or more attempts.
    pub const RETRY: i32 = 6;
}

/// Header section 8, `XmipTopologyRelation`, as it crosses.
pub mod relation {
    /// `XMIP_RELATION_WRITES_INTO`: a node into the Storage node it writes into.
    pub const WRITES_INTO: i32 = 0;
    /// `XMIP_RELATION_HANDS_WORK_TO`: a node serving a stage to each serving the next,
    /// through Xmip Storage.
    pub const HANDS_WORK_TO: i32 = 1;
    /// `XMIP_RELATION_COPIES_TO`: the first-listed Storage node to each later-listed one.
    pub const COPIES_TO: i32 = 2;
    /// `XMIP_RELATION_OPERATES`: a node declaring the operational role, to every other
    /// member.
    pub const OPERATES: i32 = 3;
    /// `XMIP_RELATION_MONITORS`: a node declaring the monitoring role, to every other
    /// member.
    pub const MONITORS: i32 = 4;
    /// `XMIP_RELATION_OPERATES_AND_MONITORS`: a node declaring both, to every other member.
    pub const OPERATES_AND_MONITORS: i32 = 5;
    /// `XMIP_RELATION_TRAFFIC`: an observed line no relation explains, inside a node or
    /// between a node and a Party; a word a reader does not know reads as it.
    pub const TRAFFIC: i32 = 6;
}

/// Header section 8, `XmipTopologyBand`, as it crosses.
pub mod band {
    /// `XMIP_BAND_OPERATION`: operational, monitoring, development or no role declared;
    /// on top.
    pub const OPERATION: i32 = 0;
    /// `XMIP_BAND_PATH`: receiving, work processing and sending, each in its column, and
    /// the Parties beside them.
    pub const PATH: i32 = 1;
    /// `XMIP_BAND_COMBINED`: a node serving more than one stage, in a lane of its own
    /// below the path.
    pub const COMBINED: i32 = 2;
    /// `XMIP_BAND_STORAGE`: Xmip Storage, at the bottom, the primary first and its
    /// standbys to its right.
    pub const STORAGE: i32 = 3;
    /// `XMIP_BAND_INSIDE`: inside a node or a stage, what a drill shows.
    pub const INSIDE: i32 = 4;
}

/// Header section 8, `XmipTopologyColumn`, as it crosses.
pub mod column {
    /// `XMIP_COLUMN_TX_PARTY`: the Parties that send into the cluster.
    pub const TX_PARTY: i32 = 0;
    /// `XMIP_COLUMN_RECEIVING`: receiving, and the Receive stage inside a node.
    pub const RECEIVING: i32 = 1;
    /// `XMIP_COLUMN_WORK_PROCESSING`: work processing alone, and the Work Process stage
    /// inside a node.
    pub const WORK_PROCESSING: i32 = 2;
    /// `XMIP_COLUMN_SENDING`: sending, and the Send stage inside a node.
    pub const SENDING: i32 = 3;
    /// `XMIP_COLUMN_RX_PARTY`: the Parties the cluster delivers to.
    pub const RX_PARTY: i32 = 4;
    /// `XMIP_COLUMN_SPANNING`: no one column: the operation band, the combined lane, the
    /// storage band, a grid.
    pub const SPANNING: i32 = 5;
}
