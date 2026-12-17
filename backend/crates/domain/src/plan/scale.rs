//! Outline lesson counts scaled to a total (shared by the gateway pipeline and the portal).

/// Scale `counts` so they sum to `total` (largest remainder, every unit at least 1).
/// If there are more units than lessons, only the first `total` units are kept.
pub fn rescale(counts: &[u32], total: u32) -> Vec<u32> {
    let n = counts.len().min(total as usize);
    if n == 0 {
        return Vec::new();
    }
    let counts = &counts[..n];
    let spare = total - n as u32; // one lesson reserved per unit
    let weights: Vec<u64> = counts
        .iter()
        .map(|c| u64::from(c.saturating_sub(1)))
        .collect();
    let wsum: u64 = weights.iter().sum();
    let (mut out, mut rema): (Vec<u32>, Vec<(u64, usize)>) = (Vec::new(), Vec::new());
    for (i, w) in weights.iter().enumerate() {
        let even = (
            u64::from(spare) / n as u64,
            u64::from((i as u32) < spare % n as u32),
        );
        let spread = u64::from(spare) * w;
        let (share, rem) = spread
            .checked_div(wsum)
            .map_or(even, |q| (q, spread % wsum));
        out.push(1 + share as u32);
        rema.push((rem, i));
    }
    let mut left = total - out.iter().sum::<u32>();
    rema.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, i) in rema.iter().cycle().take(left as usize * 2) {
        if left == 0 {
            break;
        }
        out[*i] += 1;
        left -= 1;
    }
    out
}
