use std::ops::Deref;

fn main() {
    let mut equipo: Vec<Box<dyn Attacker>> = Vec::new();

    menu();

    loop {
        println!("\nElige una opción: ");
        let mut option = String::new();
        std::io::stdin().read_line(&mut option).expect("Failed to read line");
        let option = option.trim();

        match option {
            "1" => {
                let mut alias = String::new();
                println!("Ingrese el alias del personaje: ");
                std::io::stdin().read_line(&mut alias).expect("Failed to read line");
                let alias = alias.trim().to_string();

                let force = loop {
                    println!("Ingrese un valor para la fuerza: ");
                    let mut force = String::new();
                    std::io::stdin().read_line(&mut force).expect("Failed to read line");
                    match force.trim().parse::<f64>() {
                        Ok(force) => break force,
                        Err(_) => {println!("El valor ingresado para la fuerza no es válido"); continue;},
                    };
                };

                let bonus = loop {
                    println!("Ingrese un valor para el bonus: ");
                    let mut bonus = String::new();
                    std::io::stdin().read_line(&mut bonus).expect("Failed to read line");
                    match bonus.trim().parse::<f64>() {
                        Ok(bonus) => break bonus,
                        Err(_) => {println!("El valor ingresado para el bonus no es válido"); continue;},
                    };
                };

                equipo.push(Box::new(Warrior { alias: alias.clone(), force, bonus }));
                println!("Se ha agregado al personaje {} con éxito al equipo", alias)
            }
            "2" => {
                let mut alias = String::new();
                println!("Ingrese el alias del personaje: ");
                std::io::stdin().read_line(&mut alias).expect("Failed to read line");
                let alias = alias.trim().to_string();

                let intelligence = loop {
                    println!("Ingrese un valor para la inteligencia: ");
                    let mut intelligence = String::new();
                    std::io::stdin().read_line(&mut intelligence).expect("Failed to read line");

                    match intelligence.trim().parse::<f64>() {
                        Ok(intelligence) => break intelligence,
                        Err(_) => {println!("El valor ingresado para la inteligencia no es válido"); continue;},
                    };
                };

                let mana = loop {
                    println!("Ingrese un valor para la maña: ");
                    let mut mana = String::new();
                    std::io::stdin().read_line(&mut mana).expect("Failed to read line");

                    match mana.trim().parse::<f64>() {
                        Ok(mana) => break mana,
                        Err(_) => {println!("El valor ingresado para la maña no es válido"); continue;},
                    };
                };

                equipo.push(Box::new(Magician { alias: alias.clone(), intelligence, mana}));
                println!("Se ha agregado al personaje {} con éxito al equipo", alias);
            }
            "3" => {
                show_characters(&mut equipo);
            }
            "4" => {
                let boss_life = loop {
                    println!("Ingrese un valor de vida para el jefe: ");
                    let mut boss_life = String::new();
                    std::io::stdin().read_line(&mut boss_life).expect("Failed to read line");
                    match boss_life.trim().parse::<f64>() {
                        Ok(boss_life) => break boss_life,
                        Err(_) => { println!("El valor ingresado para la vida del jefe no es válido"); continue;},
                    };
                };

                battle(&mut equipo, boss_life)
            }
            "5" => {
                println!("...saliendo del simulador de batalla");
                println!("SE HA COMPLETADO LA SALIDA CON ÉXITO"); break;
            }
            _ => {
                println!("El valor ingresado no es válido. Por favor, vuelva a intentarlo");
                continue;
            }
        }
    }
}

fn menu() {
    println!("\n--- SIMULADOR DE BATALLA RPG ---
    1. Agregar nuevo guerrero
    2. Agregar nuevo mago
    3. Mostrar personajes
    4. Batallar
    5. Salir")
}

fn print_message(a: &dyn  Attacker) {
   println!("¡[{}] ataca y causa [{}] puntos de daño!", a.name(), a.attack());
}

fn show_characters(e: &Vec<Box<dyn Attacker>>) {
    for a in e {
        print_message(a.deref());
    }
}

fn battle(e: &Vec<Box<dyn Attacker>>, mut b:f64) {

    match e.is_empty() {
        false => {
            for a in e {
                println!("\n¡[{}] ataca y causa [{}] puntos de daño!", a.name(), a.attack());

                b -= a.attack();

                if b < 0.0 {
                    b = 0.0;
                    println!("Vida restante del jefe: {}", b);
                    break;
                }

                println!("Vida restante del jefe: {}", b);
            }
        }
        true => { println!("No hay personajes disponibles para empezar la batalla. Por favor añada personajes al juego\n")}
    }
}

struct Warrior {
    alias: String,
    force: f64,
    bonus: f64
}

struct Magician {
    alias: String,
    intelligence: f64,
    mana: f64
}

impl Attacker for Warrior {
    fn name(&self) -> String {
        self.alias.clone()
    }

    fn attack(&self) -> f64 {
        self.force + self.bonus
    }
}

impl Attacker for Magician {
    fn name(&self) -> String {
        self.alias.clone()
    }

    fn attack(&self) -> f64 {
        if self.mana > 0.0 {
            self.intelligence * 2.0
        } else if self.mana == 0.0 {
            1.0
        } else {
            0.0
        }
    }
}

trait Attacker {
    fn name(&self) -> String;
    fn attack(&self) -> f64;
}
