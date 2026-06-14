pub fn profile(t: usize, atk: usize, dec: usize, prs: usize, rel: usize) -> f32 {
    let mut v: f32 = (t as f32 / atk as f32).clamp(0.0, 1.0);

    let decay_time: f32 = t.clamp(atk, prs + atk) as f32 - atk as f32;
    v *= (1.0 - decay_time / dec as f32).clamp(0.0, 1.0);

    if t >= prs {
        v *= (1.0 - ((t - prs) as f32) / rel as f32).clamp(0.0, 1.0)
    }

    v
}
