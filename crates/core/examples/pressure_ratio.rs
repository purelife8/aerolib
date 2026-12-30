fn main() -> Result<(), aerolib_core::isentropic::PressureRatioError> {
    let ratio = aerolib_core::isentropic::pressure_ratio(0.8, 1.4)?;
    println!("p0/p = {ratio:.12}");
    Ok(())
}
