#[test]
fn outline_offsets_symmetric_and_scaled() {
let o = rust_chess::pieces::outline_offsets(60.0);
assert_eq!(o.len(), 4);
let sx: f32 = o.iter().map(|p| p.0).sum();
let sy: f32 = o.iter().map(|p| p.1).sum();
assert!(sx.abs() < 0.0001 && sy.abs() < 0.0001);
assert!(o.iter().any(|p| p.0.abs() >= 1.0));
}

#[test]
fn outline_tint_dark_and_opaque() {
let c = rust_chess::pieces::outline_tint();
assert!(c.r < 0.3 && c.g < 0.3 && c.b < 0.3);
assert!(c.a >= 0.5);
}