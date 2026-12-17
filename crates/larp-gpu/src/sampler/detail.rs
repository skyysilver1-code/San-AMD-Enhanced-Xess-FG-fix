//! Runtime-only policy for dynamic console samplers. No static sampler or shader changes.
//! The console supplies the signed secondary LOD bias as a decoded float in word 12.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Detail {
    pub(super) secondary: bool,
    pub(super) minimum: u32,
}

impl Detail {
    pub(super) fn parse(value: &str) -> Self {
        let (secondary, minimum) = match value.trim() {
            "16" => (true, 16),
            "8" => (true, 8),
            "bias" => (true, 0),
            _ => (false, 0),
        };
        Self { secondary, minimum }
    }

    pub(super) fn anisotropy(self, requested: u32, filter: u32) -> u32 {
        // Only the two plain, already anisotropic D3D12 filters. Comparison,
        // minimum and maximum reduction modes have additional high bits.
        let floor = if matches!(filter, 0x54 | 0x55) { self.minimum } else { 0 };
        requested.max(floor).clamp(1, 16)
    }

    pub(super) fn bias(self, first: f32, second: f32) -> f32 {
        if !self.secondary {
            return first;
        }
        let first = if first.is_finite() { first } else { 0.0 };
        let extra = if second.is_finite() { second.clamp(-2.0, 1.9375) } else { 0.0 };
        let combined = if extra == 0.0 { first } else { first + extra };
        combined.clamp(-16.0, 15.99)
    }
}

#[cfg(test)]
mod tests {
    use super::Detail;

    #[test]
    fn absent_or_unknown_preserves_old_values() {
        for word in ["", "0", "off", "32", "other"] {
            let d = Detail::parse(word);
            assert_eq!(d.anisotropy(4, 0x55), 4);
            assert_eq!(d.bias(-0.5, 1.0), -0.5);
            assert_eq!(d.bias(-0.0, 0.5).to_bits(), (-0.0f32).to_bits());
        }
    }

    #[test]
    fn no_overrides_for_shadow_or_reduction_samplers() {
        let d = Detail::parse("16");
        for f in 0..=0x1ff {
            let result = d.anisotropy(2, f);
            assert_eq!(result, if f == 84 || f == 85 { 16 } else { 2 });
        }
    }

    #[test]
    fn floor_never_reduces_existing_detail() {
        let d = Detail::parse("8");
        assert_eq!(d.anisotropy(2, 0x55), 8);
        assert_eq!(d.anisotropy(16, 0x55), 16);
        assert_eq!(d.anisotropy(u32::MAX, 0x55), 16);
        assert_eq!(Detail::parse("bias").anisotropy(4, 0x55), 4);
    }

    #[test]
    fn secondary_bias_is_signed_and_bounded() {
        let d = Detail::parse("bias");
        assert_eq!(d.bias(0.5, -1.25), -0.75);
        assert_eq!(d.bias(-0.5, 0.75), 0.25);
        assert_eq!(d.bias(0.0, 9.0), 1.9375);
        assert_eq!(d.bias(0.0, -9.0), -2.0);
        assert_eq!(d.bias(15.0, 1.0), 15.99);
        assert_eq!(d.bias(-15.0, -2.0), -16.0);
        assert_eq!(d.bias(f32::NAN, 0.5), 0.5);
        assert_eq!(d.bias(-0.5, f32::INFINITY), -0.5);
        assert_eq!(d.bias(-0.0, 0.0).to_bits(), (-0.0f32).to_bits());
    }
}
