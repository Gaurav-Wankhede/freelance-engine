use std::collections::HashMap;

/// BM25 Okapi Mathematical Ranking Engine
#[derive(Debug, Clone)]
pub struct BM25Engine {
    pub k1: f64,
    pub b: f64,
    pub doc_count: usize,
    pub avg_doc_len: f64,
    pub doc_lengths: Vec<usize>,
    pub term_doc_freqs: HashMap<String, usize>,
    pub inverted_index: HashMap<String, Vec<(usize, usize)>>, // term -> [(doc_id, term_freq)]
}

impl BM25Engine {
    pub fn new(k1: f64, b: f64) -> Self {
        Self {
            k1,
            b,
            doc_count: 0,
            avg_doc_len: 0.0,
            doc_lengths: Vec::new(),
            term_doc_freqs: HashMap::new(),
            inverted_index: HashMap::new(),
        }
    }

    pub fn index_corpus(&mut self, documents: &[String]) {
        self.doc_count = documents.len();
        self.doc_lengths.clear();
        self.term_doc_freqs.clear();
        self.inverted_index.clear();

        if self.doc_count == 0 {
            return;
        }

        let mut total_len = 0;
        for (doc_id, doc) in documents.iter().enumerate() {
            let tokens = tokenize(doc);
            let len = tokens.len();
            self.doc_lengths.push(len);
            total_len += len;

            let mut freq_map: HashMap<String, usize> = HashMap::new();
            for t in tokens {
                *freq_map.entry(t).or_insert(0) += 1;
            }

            for (term, freq) in freq_map {
                *self.term_doc_freqs.entry(term.clone()).or_insert(0) += 1;
                self.inverted_index.entry(term).or_default().push((doc_id, freq));
            }
        }

        self.avg_doc_len = total_len as f64 / self.doc_count as f64;
    }

    /// Computes Robertson-Spärck Jones IDF: log((N - n + 0.5) / (n + 0.5) + 1.0)
    pub fn idf(&self, term: &str) -> f64 {
        if self.doc_count == 0 {
            return 0.0;
        }
        let n = *self.term_doc_freqs.get(term).unwrap_or(&0) as f64;
        let big_n = self.doc_count as f64;
        ((big_n - n + 0.5) / (n + 0.5) + 1.0).ln().max(0.0)
    }

    /// Computes full BM25 Score for a given query against all indexed documents
    pub fn score_query(&self, query: &str) -> Vec<(usize, f64)> {
        if self.doc_count == 0 {
            return Vec::new();
        }

        let query_tokens = tokenize(query);
        if query_tokens.is_empty() {
            return Vec::new();
        }

        let mut scores: HashMap<usize, f64> = HashMap::new();

        for term in &query_tokens {
            if let Some(postings) = self.inverted_index.get(term) {
                let idf_val = self.idf(term);
                for &(doc_id, tf) in postings {
                    let doc_len = self.doc_lengths[doc_id] as f64;
                    let num = tf as f64 * (self.k1 + 1.0);
                    let denom = tf as f64 + self.k1 * (1.0 - self.b + self.b * (doc_len / self.avg_doc_len.max(1.0)));
                    let score = idf_val * (num / denom);
                    *scores.entry(doc_id).or_insert(0.0) += score;
                }
            }
        }

        let mut ranked: Vec<(usize, f64)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        ranked
    }
}

pub fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() >= 2)
        .map(|s| s.to_string())
        .collect()
}
