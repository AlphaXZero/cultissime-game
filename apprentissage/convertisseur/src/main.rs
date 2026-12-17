fn main() {
    let temp_a = c_to_f(100.);
    let temp_b = c_to_f(-40.);
    let cc = f_to_c(c_to_f(20.));
    println!(
        "100°C en °F : {temp_a}\n\
         -40°C en °F : {temp_b}\n\
         20°C convertit en °F puis reconvertit en °C : {cc}"
    );
}

fn c_to_f(c: f64) -> f64 {
    (c * 1.8) + 32.
}

fn f_to_c(f: f64) -> f64 {
    (f - 32.) / 1.8
}
