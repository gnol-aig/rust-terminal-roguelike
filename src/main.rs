const W: usize = 50;
const H: usize = 24;

struct Vector2 {
    x: usize,
    y: usize,
}

fn render_map() {}

fn main() {
    let map = [['#'; W]; H];

    let mut player_pos: Vector2 = Vector2 { x: 1, y: 1 };

    for line in map {
        for c in line {
            print!("{}", c);
        }
        println!();
    }
}
