// https://github.com/TobiasSimon/MadgwickTests/commit/4f76ef1475219bedbdba7afab297e3468d9e7c44#diff-7762779e8aad311ce8f66cf71f1dd7922ab28a2d8035789ec0878489e2fb53a0R230
#[inline(always)]
pub fn inv_sqrt(x: f32) -> f32 {
    let i = 0x5F1F1412 - (x.to_bits() >> 1);
    let tmp = f32::from_bits(i);
    tmp * (1.69000231f32 - 0.714158168f32 * x * tmp * tmp)
}
