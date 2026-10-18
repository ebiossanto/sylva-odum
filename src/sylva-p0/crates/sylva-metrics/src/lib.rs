//! Sylva P0 — Métricas e campanha experimental (Fase 11, scaffolding).
//!
//! Agregações incrementais, séries temporais, checkpoints e exportação
//! CSV/JSON para a campanha experimental E0–E10. Integração profunda com o
//! motor de simulação é o próximo passo.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TimeSeries {
    pub name: String,
    pub points: Vec<(u64, f64)>,
}

impl TimeSeries {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            points: Vec::new(),
        }
    }

    pub fn push(&mut self, tick: u64, value: f64) {
        self.points.push((tick, value));
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn last(&self) -> Option<(u64, f64)> {
        self.points.last().copied()
    }

    pub fn mean(&self) -> f64 {
        if self.points.is_empty() {
            0.0
        } else {
            self.points.iter().map(|(_, v)| v).sum::<f64>() / self.points.len() as f64
        }
    }

    pub fn min(&self) -> f64 {
        self.points
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::INFINITY, f64::min)
    }

    pub fn max(&self) -> f64 {
        self.points
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::NEG_INFINITY, f64::max)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricsAggregator {
    pub counters: BTreeMap<String, u64>,
    pub sums: BTreeMap<String, f64>,
    pub counts: BTreeMap<String, u64>,
    pub series: BTreeMap<String, TimeSeries>,
}

impl MetricsAggregator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment(&mut self, key: &str, amount: u64) {
        *self.counters.entry(key.to_string()).or_insert(0) += amount;
    }

    pub fn add(&mut self, key: &str, value: f64) {
        *self.sums.entry(key.to_string()).or_insert(0.0) += value;
        *self.counts.entry(key.to_string()).or_insert(0) += 1;
    }

    pub fn mean(&self, key: &str) -> f64 {
        let sum = self.sums.get(key).copied().unwrap_or(0.0);
        let count = self.counts.get(key).copied().unwrap_or(0);
        if count == 0 {
            0.0
        } else {
            sum / count as f64
        }
    }

    pub fn counter(&self, key: &str) -> u64 {
        self.counters.get(key).copied().unwrap_or(0)
    }

    pub fn record_series(&mut self, name: &str, tick: u64, value: f64) {
        let series = self
            .series
            .entry(name.to_string())
            .or_insert_with(|| TimeSeries::new(name));
        series.push(tick, value);
    }

    pub fn series(&self, name: &str) -> Option<&TimeSeries> {
        self.series.get(name)
    }

    /// Exporta todas as séries como CSV (cabeçalho + linhas tick,valor por série).
    pub fn export_csv(&self) -> String {
        let mut out = String::new();
        out.push_str("series,tick,value\n");
        for (name, series) in &self.series {
            for (tick, value) in &series.points {
                out.push_str(&format!("{},{},{}\n", name, tick, value));
            }
        }
        out
    }

    /// Exporta contadores e médias como JSON simples.
    pub fn export_json(&self) -> String {
        let mut out = String::from("{\n");
        out.push_str("  \"counters\": {\n");
        let mut first = true;
        for (k, v) in &self.counters {
            if !first {
                out.push_str(",\n");
            }
            first = false;
            out.push_str(&format!("    \"{}\": {}", k, v));
        }
        out.push_str("\n  },\n");
        out.push_str("  \"means\": {\n");
        let mut first = true;
        for k in self.sums.keys() {
            if !first {
                out.push_str(",\n");
            }
            first = false;
            out.push_str(&format!("    \"{}\": {}", k, self.mean(k)));
        }
        out.push_str("\n  }\n}\n");
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub tick: u64,
    pub digest: String,
    pub metrics: MetricsAggregator,
}

impl Checkpoint {
    pub fn new(tick: u64, digest: impl Into<String>, metrics: MetricsAggregator) -> Self {
        Self {
            tick,
            digest: digest.into(),
            metrics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_series_basic() {
        let mut ts = TimeSeries::new("cap");
        assert!(ts.is_empty());
        ts.push(1, 10.0);
        ts.push(2, 20.0);
        assert_eq!(ts.len(), 2);
        assert_eq!(ts.last(), Some((2, 20.0)));
        assert_eq!(ts.mean(), 15.0);
        assert_eq!(ts.min(), 10.0);
        assert_eq!(ts.max(), 20.0);
    }

    #[test]
    fn aggregator_counters_and_means() {
        let mut agg = MetricsAggregator::new();
        agg.increment("tasks_done", 3);
        agg.increment("tasks_done", 2);
        assert_eq!(agg.counter("tasks_done"), 5);

        agg.add("latency", 10.0);
        agg.add("latency", 20.0);
        agg.add("latency", 30.0);
        assert_eq!(agg.mean("latency"), 20.0);
        assert_eq!(agg.mean("missing"), 0.0);
    }

    #[test]
    fn aggregator_series_and_export() {
        let mut agg = MetricsAggregator::new();
        agg.record_series("cap", 1, 1.0);
        agg.record_series("cap", 2, 2.0);
        assert_eq!(agg.series("cap").unwrap().len(), 2);
        let csv = agg.export_csv();
        assert!(csv.contains("series,tick,value"));
        assert!(csv.contains("cap,1,1"));
        assert!(csv.contains("cap,2,2"));
        let json = agg.export_json();
        assert!(json.contains("\"counters\""));
        assert!(json.contains("\"means\""));
    }

    #[test]
    fn checkpoint_roundtrip() {
        let mut agg = MetricsAggregator::new();
        agg.increment("x", 7);
        let cp = Checkpoint::new(42, "abc123", agg);
        assert_eq!(cp.tick, 42);
        assert_eq!(cp.digest, "abc123");
        assert_eq!(cp.metrics.counter("x"), 7);
    }

    #[test]
    fn empty_series_mean_is_zero() {
        let ts = TimeSeries::new("empty");
        assert_eq!(ts.mean(), 0.0);
        assert_eq!(ts.min(), f64::INFINITY);
        assert_eq!(ts.max(), f64::NEG_INFINITY);
    }
}