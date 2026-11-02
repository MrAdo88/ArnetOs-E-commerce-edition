//! Foundation for the ARNET efficient local LLM resource controller.
//! Logical memory reservations are NOT physical VRAM allocations or GPU unloads.
//! The backend must confirm a real unload before confirm_sleep is invoked.

use crate::studio_engine::Hardware;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind { DedicatedGpu, Unified, SystemRam, Unknown }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceBudget {
    pub kind: MemoryKind,
    pub detected_mb: Option<u64>,
    pub usable_mb: Option<u64>,
    pub recommended_parallel_requests: usize,
}

impl DeviceBudget {
    pub fn from_hardware(hw: &Hardware) -> Self {
        let (kind, detected_mb) = if hw.unified_memory {
            (MemoryKind::Unified, hw.ram_mb)
        } else if let Some(vram) = hw.gpus.iter().filter_map(|g| g.vram_mb).filter(|v| *v > 0).max() {
            (MemoryKind::DedicatedGpu, Some(vram))
        } else if hw.ram_mb.is_some() {
            (MemoryKind::SystemRam, hw.ram_mb)
        } else {
            (MemoryKind::Unknown, None)
        };
        // 25% reserve, at least 1 GiB GPU / 2 GiB shared or system RAM.
        // Total memory is NOT a live free-memory measurement; re-probe later.
        let usable_mb = detected_mb.map(|total| {
            let reserve_floor = if kind == MemoryKind::DedicatedGpu { 1024 } else { 2048 };
            total.saturating_sub((total / 4).max(reserve_floor))
        });
        let recommended_parallel_requests =
            if usable_mb.is_some_and(|m| m >= 16 * 1024) { 2 } else { 1 };
        Self { kind, detected_mb, usable_mb, recommended_parallel_requests }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdmissionError {
    InvalidModel,
    Busy,
    CapacityUnknown,
    EstimateChanged,
    InsufficientCapacity { requested_mb: u64, available_mb: u64 },
    SleepRequired { candidates: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub request_id: u64,
    pub model: String,
}

#[derive(Debug)]
struct ModelResidency {
    estimate_mb: u64,
    active_refs: usize,
    last_used: u64,
}

/// Fail-closed, single-control-plane admission ledger.
/// A future thread-safe service must serialize access across agent processes.
#[derive(Debug)]
pub struct AdmissionController {
    pub budget: DeviceBudget,
    max_parallel: usize,
    next_id: u64,
    tick: u64,
    active: BTreeMap<u64, String>,
    resident: BTreeMap<String, ModelResidency>,
}

impl AdmissionController {
    pub fn new(budget: DeviceBudget) -> Self {
        let max_parallel = budget.recommended_parallel_requests;
        Self { budget, max_parallel, next_id: 1, tick: 0, active: BTreeMap::new(), resident: BTreeMap::new() }
    }

    pub fn active_count(&self) -> usize { self.active.len() }
    pub fn resident_count(&self) -> usize { self.resident.len() }
    pub fn reserved_mb(&self) -> u64 {
        self.resident.values().fold(0, |sum: u64, m| sum.saturating_add(m.estimate_mb))
    }
    pub fn is_active(&self, model: &str) -> bool {
        self.resident.get(model).is_some_and(|m| m.active_refs > 0)
    }

    /// Reserve for inference, deduplicating the same resident model across agents.
    /// If evictions are needed, return candidates WITHOUT freeing their ledger.
    pub fn begin(&mut self, model: &str, estimate_mb: u64) -> Result<Lease, AdmissionError> {
        if model.is_empty() || model.trim() != model || estimate_mb == 0 {
            return Err(AdmissionError::InvalidModel);
        }
        if self.active.len() >= self.max_parallel {
            return Err(AdmissionError::Busy);
        }
        let capacity = self.budget.usable_mb.ok_or(AdmissionError::CapacityUnknown)?;
        if let Some(existing) = self.resident.get(model) {
            if existing.estimate_mb != estimate_mb {
                return Err(AdmissionError::EstimateChanged);
            }
        } else if self.reserved_mb().saturating_add(estimate_mb) > capacity {
            // Prefer least-recently-used INACTIVE resident models.
            let mut idle: Vec<(&str, &ModelResidency)> = self.resident.iter()
                .filter(|(_, m)| m.active_refs == 0)
                .map(|(name, m)| (name.as_str(), m))
                .collect();
            idle.sort_by_key(|(name, m)| (m.last_used, *name));
            let mut potential_mb = 0u64;
            let mut candidates = Vec::new();
            for (name, entry) in idle {
                potential_mb = potential_mb.saturating_add(entry.estimate_mb);
                candidates.push(name.to_string());
                if self.reserved_mb().saturating_sub(potential_mb).saturating_add(estimate_mb) <= capacity {
                    return Err(AdmissionError::SleepRequired { candidates });
                }
            }
            return Err(AdmissionError::InsufficientCapacity {
                requested_mb: estimate_mb,
                available_mb: capacity.saturating_sub(self.reserved_mb().saturating_sub(potential_mb)),
            });
        }
        if estimate_mb > capacity {
            return Err(AdmissionError::InsufficientCapacity { requested_mb: estimate_mb, available_mb: capacity });
        }
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).ok_or(AdmissionError::Busy)?;
        let entry = self.resident.entry(model.to_string()).or_insert(ModelResidency {
            estimate_mb, active_refs: 0, last_used: 0,
        });
        entry.active_refs += 1;
        self.active.insert(id, model.to_string());
        Ok(Lease { request_id: id, model: model.to_string() })
    }

    /// A completed request releases only its reference; the weights are still resident.
    pub fn finish(&mut self, lease: &Lease) -> bool {
        if self.active.get(&lease.request_id).map(String::as_str) != Some(lease.model.as_str()) {
            return false;
        }
        self.active.remove(&lease.request_id);
        self.tick = self.tick.saturating_add(1);
        if let Some(model) = self.resident.get_mut(&lease.model) {
            model.active_refs -= 1;
            model.last_used = self.tick;
        }
        true
    }

    pub fn cancel(&mut self, lease: &Lease) -> bool { self.finish(lease) }

    /// Only call after the backend has physically confirmed unloading the model.
    pub fn confirm_sleep(&mut self, model: &str) -> bool {
        if self.resident.get(model).is_some_and(|m| m.active_refs == 0) {
            self.resident.remove(model);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio_engine::Gpu;

    fn budget(mb: Option<u64>, slots: usize) -> DeviceBudget {
        DeviceBudget {
            kind: MemoryKind::DedicatedGpu, detected_mb: mb,
            usable_mb: mb, recommended_parallel_requests: slots,
        }
    }

    #[test]
    fn budget_respects_hardware_and_unknown_values() {
        let gpu = Hardware {
            ram_mb: Some(32_768),
            gpus: vec![Gpu { name: "RTX".into(), vendor: "nvidia".into(), vram_mb: Some(8_192) }],
            ..Hardware::default()
        };
        let p = DeviceBudget::from_hardware(&gpu);
        assert_eq!((p.kind, p.usable_mb, p.recommended_parallel_requests),
                   (MemoryKind::DedicatedGpu, Some(6_144), 1));
        let mac = Hardware { ram_mb: Some(32_768), unified_memory: true, ..Hardware::default() };
        let p = DeviceBudget::from_hardware(&mac);
        assert_eq!((p.kind, p.usable_mb, p.recommended_parallel_requests),
                   (MemoryKind::Unified, Some(24_576), 2));
        let cpu = Hardware { ram_mb: Some(8_192), ..Hardware::default() };
        assert_eq!(DeviceBudget::from_hardware(&cpu).usable_mb, Some(6_144));
        assert_eq!(DeviceBudget::from_hardware(&Hardware::default()).usable_mb, None);
    }

    #[test]
    fn shares_one_reservation_without_double_counting_model() {
        let mut c = AdmissionController::new(budget(Some(6_000), 2));
        let first = c.begin("model", 4_500).unwrap();
        let second = c.begin("model", 4_500).unwrap();
        assert_eq!((c.active_count(), c.resident_count(), c.reserved_mb()), (2, 1, 4_500));
        assert_eq!(c.begin("model", 4_500), Err(AdmissionError::Busy));
        assert!(!c.confirm_sleep("model"));
        assert!(c.finish(&first));
        assert!(!c.finish(&first));
        assert!(!c.confirm_sleep("model"));
        assert!(c.cancel(&second));
        assert_eq!(c.reserved_mb(), 4_500, "finishing does not imply physical unload");
        assert!(c.confirm_sleep("model"));
        assert_eq!(c.reserved_mb(), 0);
    }

    #[test]
    fn sleep_is_proposed_not_executed_and_never_evicts_active_model() {
        let mut c = AdmissionController::new(budget(Some(6_000), 2));
        let first = c.begin("a", 3_000).unwrap();
        assert_eq!(c.begin("b", 4_000), Err(AdmissionError::InsufficientCapacity {
            requested_mb: 4_000, available_mb: 3_000,
        }));
        assert!(c.finish(&first));
        assert_eq!(c.begin("b", 4_000),
                   Err(AdmissionError::SleepRequired { candidates: vec!["a".into()] }));
        assert_eq!(c.reserved_mb(), 3_000);
        assert!(c.confirm_sleep("a"));
        let b = c.begin("b", 4_000).unwrap();
        assert!(c.is_active("b"));
        assert!(!c.confirm_sleep("b"));
        assert!(c.finish(&b));
        assert!(c.confirm_sleep("b"));
    }

    #[test]
    fn unknown_hardware_and_mismatched_leases_are_safe() {
        let mut unknown = AdmissionController::new(budget(None, 1));
        assert_eq!(unknown.begin("model", 100), Err(AdmissionError::CapacityUnknown));
        let mut c = AdmissionController::new(budget(Some(4_000), 2));
        assert_eq!(c.begin("", 1), Err(AdmissionError::InvalidModel));
        assert_eq!(c.begin("model", 0), Err(AdmissionError::InvalidModel));
        let a = c.begin("model", 2_500).unwrap();
        assert_eq!(c.begin("model", 2_000), Err(AdmissionError::EstimateChanged));
        assert!(!c.finish(&Lease { request_id: a.request_id, model: "other".into() }));
        assert!(c.finish(&a));
    }

    #[test]
    fn idle_lru_is_evicted_before_recent_model() {
        let mut c = AdmissionController::new(budget(Some(7_000), 2));
        let a = c.begin("old", 2_000).unwrap();
        assert!(c.finish(&a));
        let b = c.begin("new", 2_000).unwrap();
        assert!(c.finish(&b));
        assert_eq!(c.begin("large", 5_000),
                   Err(AdmissionError::SleepRequired { candidates: vec!["old".into()] }));
        assert_eq!(c.resident_count(), 2);
    }
}
