use std::io::stdin;

fn main(){
    let (mut A , mut B) = (String::new(),String::new());
    
    stdin()
        .read_line( &mut A)
        .expect("Erro!");
    
    stdin()
        .read_line( &mut B)
        .expect("Erro!");

    let A : i64 = A.trim().parse().expect("Erro");
    let B : i64 = B.trim().parse().expect("Erro");

    let SOMA : i64 = A + B;

    println!("SOMA = {}",SOMA);
}