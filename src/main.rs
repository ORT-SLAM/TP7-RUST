use std::f64::consts::PI;
use std::fmt;

// ============================================================
// Exercice 1 — Fonction générique min
// ============================================================
// T: PartialOrd = "T doit pouvoir être comparé avec < et >"
// Ça marche avec i32, f64, char, String, etc.
fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

// ============================================================
// Exercice 2 — Trait Shape avec Circle et Rectangle
// ============================================================

// Le trait définit le CONTRAT : toute Shape doit avoir area() et perimeter()
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

// Les structs ont besoin de CHAMPS pour stocker leurs dimensions
struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

// On implémente le trait Shape pour Circle
impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * PI * self.radius
    }
}

// On implémente le trait Shape pour Rectangle
impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

// ============================================================
// Exercice 3 — Display pour Matrix
// ============================================================
//
// Matrix([[f64; 2]; 2]) — C'est quoi cette syntaxe ?
// ───────────────────────
// C'est un "tuple struct" : une struct avec UN champ sans nom.
// Le champ est de type [[f64; 2]; 2] :
//   [f64; 2]       = un tableau de 2 floats (une ligne)
//   [[f64; 2]; 2]  = un tableau de 2 lignes = une matrice 2×2
//
// Exemple : Matrix([[1.0, 2.0], [3.0, 4.0]])
//           → ligne 0 : [1.0, 2.0]
//           → ligne 1 : [3.0, 4.0]
//
// Display c'est le trait qui permet d'afficher avec println!("{}", ma_matrice)
// Au lieu du format debug {:?}, on définit un affichage propre.
// On accède au tableau avec self.0 car c'est le premier (et seul) champ.

struct Matrix([[f64; 2]; 2]);

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // self.0 = le tableau [[f64; 2]; 2]
        // self.0[0] = la première ligne [f64; 2]
        // self.0[0][0] = le premier élément de la première ligne
        write!(
            f,
            "| {:.2}  {:.2} |\n| {:.2}  {:.2} |",
            self.0[0][0], self.0[0][1],
            self.0[1][0], self.0[1][1]
        )
    }
}

fn main() {
    // Exercice 1
    println!("--- min ---");
    println!("min(12, 9) = {}", min(12, 9));
    println!("min(3.14, 2.71) = {}", min(3.14, 2.71));
    println!("min('z', 'a') = {}", min('z', 'a'));

    // Exercice 2
    // Vec<Box<dyn Shape>> = un vecteur qui peut contenir des Circle ET des
    // Rectangle dans la même liste (grâce à dyn Shape, voir chapitre 08)
    println!("\n--- shapes ---");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 4.0, height: 6.0 }),
        Box::new(Circle { radius: 1.0 }),
    ];

    for shape in &shapes {
        println!("Aire : {:.2}, Périmètre : {:.2}", shape.area(), shape.perimeter());
    }

    // Exercice 3
    println!("\n--- matrix ---");
    let m = Matrix([[1.0, 2.0], [3.0, 4.0]]);
    // Grâce à Display, on peut utiliser {} directement
    println!("{m}");
}
