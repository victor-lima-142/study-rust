fn main() {
    test_arrays_without_loop();
    println!("\n------------------------\n");
    test_arrays_with_loop();
    println!("\n------------------------\n");
    test_arrays_with_loop_len();
    println!("\n------------------------\n");
    matrix();
}

fn test_arrays_without_loop() {
    let notes = [10f32, 7.8, 37f32, 3f32, 9.3];
    println!("Note: {:?}", notes[0]);
    println!("Note: {:?}", notes[1]);
    println!("Note: {:?}", notes[2]);
    println!("Note: {:?}", notes[3]);
    println!("Note: {:?}", notes[4]);
}

fn test_arrays_with_loop() {
    let notes = [10f32, 7.8, 37f32, 3f32, 9.3];
    for n in &notes {
        println!("Note: {:?}", n);
    }
}

fn test_arrays_with_loop_len() {
    let notes = [10f32, 7.8, 37f32, 3f32, 9.3];
    for n in 0..notes.len() {
        println!("Note: {:?}", notes[n]);
    }
}

fn matrix() {
    let matrix: [[f32;3]; 2] = [
        [0f32, 2.2, 3.3],
        [7.8,5.6,9.4]
    ];
    for m in matrix {
        for s in m {
            println!("Parent: {:?} | Matrix: {:?}", m, s);
        }
    }
}