use std::io::stdin;

fn main(){
    let (mut A, mut B, mut C) = (String::new(),String::new(),String::new());
    const PESO_NOTA_UM: f64 = 2.0;
    const PESO_NOTA_DOIS: f64 = 3.0;
    const PESO_NOTA_TRES: f64 = 5.0;

    stdin()
        .read_line( &mut A)
        .expect("Erro");

    stdin()
        .read_line( &mut B)
        .expect("Erro");

    stdin()
        .read_line( &mut C)
        .expect("Erro");

    let A : f64 = A.trim().parse().expect("Erro");

    let B : f64 = B.trim().parse().expect("Erro");

    let C : f64 = C.trim().parse().expect("Erro");

    let MEDIA : f64 = ((A * PESO_NOTA_UM) + (B * PESO_NOTA_DOIS) + (C * PESO_NOTA_TRES))/(PESO_NOTA_UM + PESO_NOTA_DOIS + PESO_NOTA_TRES);

    println!("MEDIA = {:.1}",MEDIA);
}