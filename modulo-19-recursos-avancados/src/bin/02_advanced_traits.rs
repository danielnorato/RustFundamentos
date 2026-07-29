// Capítulo 19.2: Traits Avançados (Associated Types, Default Generic Type Parameters, Supertraits)

use std::ops::Add;

#[derive(Debug, PartialEq)]
struct Milimetros(u32);

#[derive(Debug, PartialEq)]
struct Metros(u32);

// Sobrecarga de operador com tipo genérico padrão (Default Generic Type Parameter)
impl Add<Metros> for Milimetros {
    type Output = Milimetros;

    fn add(self, outro: Metros) -> Milimetros {
        Milimetros(self.0 + (outro.0 * 1000))
    }
}

// Supertraits: Exigindo que uma trait dependa de outra (ex: Display)
use std::fmt;

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("* {} *", output);
        println!("{}", "*".repeat(len + 4));
    }
}

struct Ponto {
    x: i32,
    y: i32,
}

impl fmt::Display for Ponto {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl OutlinePrint for Ponto {}

fn main() {
    println!("=== 19.2 Traits Avançados ===");

    let total = Milimetros(500) + Metros(2);
    println!("500mm + 2m = {:?}", total);

    let p = Ponto { x: 1, y: 3 };
    p.outline_print();
}
