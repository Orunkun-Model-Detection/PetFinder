//! Burn integration smoke test, not a trained fundraising model.
use burn::tensor::{Device, Tensor};

pub fn tensor_smoke() -> Vec<f32> {
    let device = Device::default();
    let values = Tensor::<1>::from_floats([1.0, 2.0, 3.0], &device) * 2.0;
    values
        .into_data()
        .try_to_vec::<f32>()
        .expect("float tensor has float data")
}

#[cfg(test)]
mod tests {
    #[test]
    fn executes_on_the_burn_cpu_backend() {
        assert_eq!(super::tensor_smoke(), vec![2.0, 4.0, 6.0]);
    }
}
