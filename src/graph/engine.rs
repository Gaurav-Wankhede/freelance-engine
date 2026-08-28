use petgraph::graph::{Graph, NodeIndex};
use petgraph::visit::EdgeRef;
use petgraph::Directed;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodeType {
    Skill { domain: String, weight: f64 },
    ClientDemand { importance: f64 },
    ProofProject { url: String, weight: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdgeType {
    Demands { weight: f64 },
    Demonstrates { confidence: f64 },
    RelatesTo { affinity: f64 },
}

pub struct FreelanceKnowledgeGraph {
    pub graph: Graph<String, EdgeType, Directed>,
    pub node_types: HashMap<NodeIndex, NodeType>,
    pub label_to_node: HashMap<String, NodeIndex>,
}

impl Default for FreelanceKnowledgeGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl FreelanceKnowledgeGraph {
    pub fn new() -> Self {
        Self {
            graph: Graph::new(),
            node_types: HashMap::new(),
            label_to_node: HashMap::new(),
        }
    }

    pub fn add_skill(&mut self, name: &str, domain: &str, weight: f64) -> NodeIndex {
        if let Some(&idx) = self.label_to_node.get(name) {
            return idx;
        }
        let idx = self.graph.add_node(name.to_string());
        self.node_types.insert(
            idx,
            NodeType::Skill {
                domain: domain.to_string(),
                weight,
            },
        );
        self.label_to_node.insert(name.to_string(), idx);
        idx
    }

    pub fn add_demand(&mut self, demand_label: &str, importance: f64) -> NodeIndex {
        if let Some(&idx) = self.label_to_node.get(demand_label) {
            return idx;
        }
        let idx = self.graph.add_node(demand_label.to_string());
        self.node_types.insert(
            idx,
            NodeType::ClientDemand { importance },
        );
        self.label_to_node.insert(demand_label.to_string(), idx);
        idx
    }

    pub fn add_proof_project(&mut self, project_name: &str, url: &str, weight: f64) -> NodeIndex {
        if let Some(&idx) = self.label_to_node.get(project_name) {
            return idx;
        }
        let idx = self.graph.add_node(project_name.to_string());
        self.node_types.insert(
            idx,
            NodeType::ProofProject {
                url: url.to_string(),
                weight,
            },
        );
        self.label_to_node.insert(project_name.to_string(), idx);
        idx
    }

    pub fn connect(&mut self, from: NodeIndex, to: NodeIndex, edge: EdgeType) {
        self.graph.add_edge(from, to, edge);
    }

    /// Computes mathematical Personalized Random Walk with Restart (RWR)
    /// across the Directed Knowledge Graph starting from client demand seed nodes.
    /// Formula: p^{(t+1)} = (1 - \alpha) * W * p^{(t)} + \alpha * p^{(0)}
    pub fn compute_personalized_rwr(
        &self,
        seed_demand_nodes: &[NodeIndex],
        alpha: f64,
        max_iterations: usize,
    ) -> HashMap<NodeIndex, f64> {
        let n = self.graph.node_count();
        if n == 0 || seed_demand_nodes.is_empty() {
            return HashMap::new();
        }

        let seed_weight = 1.0 / (seed_demand_nodes.len() as f64);
        let mut p = vec![0.0; n];
        let mut p0 = vec![0.0; n];

        for &node in seed_demand_nodes {
            let idx = node.index();
            if idx < n {
                p[idx] = seed_weight;
                p0[idx] = seed_weight;
            }
        }

        for _ in 0..max_iterations {
            let mut next_p = vec![0.0; n];

            for node in self.graph.node_indices() {
                let u = node.index();
                let prob_u = p[u];
                if prob_u <= 0.0 {
                    continue;
                }

                let mut out_edges = Vec::new();
                for edge in self.graph.edges_directed(node, petgraph::Direction::Outgoing) {
                    let target = edge.target().index();
                    let weight = match edge.weight() {
                        EdgeType::Demands { weight } => *weight,
                        EdgeType::Demonstrates { confidence } => *confidence,
                        EdgeType::RelatesTo { affinity } => *affinity,
                    };
                    out_edges.push((target, weight));
                }

                let total_weight: f64 = out_edges.iter().map(|e| e.1).sum();
                if total_weight > 0.0 {
                    for (v, weight) in out_edges {
                        let transition_prob = weight / total_weight;
                        next_p[v] += (1.0 - alpha) * prob_u * transition_prob;
                    }
                } else {
                    for v in 0..n {
                        next_p[v] += (1.0 - alpha) * prob_u * (1.0 / n as f64);
                    }
                }
            }

            for i in 0..n {
                next_p[i] += alpha * p0[i];
            }

            p = next_p;
        }

        let mut results = HashMap::new();
        for node in self.graph.node_indices() {
            let u = node.index();
            if u < n {
                results.insert(node, p[u]);
            }
        }
        results
    }
}
