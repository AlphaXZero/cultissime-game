fn main() {
    let mut mise = 1;
    let mut tours = 0;

    let resultat = loop {
        mise *= 2;
        tours += 1;
        if mise > 100 {
            break tours;
        }
    };

    println!("{resultat} tours, mise finale : {mise}");
}
