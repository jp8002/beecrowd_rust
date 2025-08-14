use std::io::stdin;

fn main(){

    const n : f64 = 3.14159;
    let mut raio = String::new();

    stdin()
        .read_line(&mut raio)
        .expect("Erro ao ler input");

    let raio : f64 = raio.trim()
                    .parse()
                    .expect("Erro!");

    let area = n * raio.powf(2.0);
    
    println!("A={:.4}",area);
}