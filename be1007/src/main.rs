
use std::io::stdin;

fn main(){

    let (mut A,mut B,mut C,mut D) = (String::new(),String::new(),String::new(), String::new());

    stdin()
        .read_line( &mut A)
        .expect("Erro"); 

    stdin()
        .read_line( &mut B)
        .expect("Erro"); 

    stdin()
        .read_line( &mut C)
        .expect("Erro");

    stdin()
        .read_line( &mut D)
        .expect("Erro");
    
    let A : i64 = A.trim().parse().expect("Erro");
    
    let B : i64 = B.trim().parse().expect("Erro");
    
    let C : i64 = C.trim().parse().expect("Erro");
    
    let D : i64 = D.trim().parse().expect("Erro");

    let DIFERENCA = A * B - C * D;

    println!("DIFERENCA = {}", DIFERENCA);

}