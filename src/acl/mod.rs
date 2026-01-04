use ipnet::IpNet;
use std::net::IpAddr;

use crate::net::NodeId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AclAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AclDirection {
    Inbound,
    Outbound,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AclMatch {
    Node(NodeId),
    Ip(IpAddr),
    Subnet(IpNet),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AclRule {
    pub action: AclAction,
    pub direction: AclDirection,
    pub matcher: AclMatch,
}

#[derive(Debug, Clone, Default)]
pub struct AclSet {
    rules: Vec<AclRule>,
}

impl AclSet {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule(&mut self, rule: AclRule) {
        self.rules.push(rule);
    }

    pub fn check_inbound(&self, node_id: &NodeId, ip: IpAddr) -> bool {
        self.check(AclDirection::Inbound, node_id, ip)
    }

    pub fn check_outbound(&self, node_id: &NodeId, ip: IpAddr) -> bool {
        self.check(AclDirection::Outbound, node_id, ip)
    }

    fn check(&self, dir: AclDirection, node_id: &NodeId, ip: IpAddr) -> bool {
        for rule in &self.rules {
            if !rule_applies_to_direction(&rule.direction, &dir) {
                continue;
            }

            if rule_matches(&rule.matcher, node_id, ip) {
                return rule.action == AclAction::Allow;
            }
        }

        // Default deny
        false
    }
}

fn rule_applies_to_direction(rule_dir: &AclDirection, check_dir: &AclDirection) -> bool {
    matches!(
        (rule_dir, check_dir),
        (AclDirection::Both, _)
            | (AclDirection::Inbound, AclDirection::Inbound)
            | (AclDirection::Outbound, AclDirection::Outbound)
    )
}

fn rule_matches(matcher: &AclMatch, node_id: &NodeId, ip: IpAddr) -> bool {
    match matcher {
        AclMatch::Node(n) => n == node_id,
        AclMatch::Ip(addr) => *addr == ip,
        AclMatch::Subnet(net) => net.contains(&ip),
    }
}
