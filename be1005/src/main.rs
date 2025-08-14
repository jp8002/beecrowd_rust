
use std::io::stdin;

fn main(){
    let (mut A, mut B) = (String::new(),String::new());
    const PESO_NOTA_UM : f64 = 3.5;
    const PESO_NOTA_DOIS : f64 = 7.5;

    stdin()
        .read_line( &mut A)
        .expect("Erro");

    stdin()
        .read_line( &mut B)
        .expect("Erro");

    let A : f64 = A.trim().parse().expect("Erro");
    
    let B : f64 = B.trim().parse().expect("Erro");

    let MEDIA = ((A * PESO_NOTA_UM) + (B * PESO_NOTA_DOIS))/(PESO_NOTA_UM + PESO_NOTA_DOIS);

    println!("MEDIA = {:.5}",MEDIA);
}