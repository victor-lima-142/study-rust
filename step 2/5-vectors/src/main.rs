fn main() {
    vectors();
}

fn vectors() {
    let mut notes: Vec<f32> = Vec::new();
    println!("Notes: {:?} | Notes len: {:?}\n", notes, notes.len());
    add_note(9.5, &mut notes);
    println!("Notes: {:?}", notes);
    add_note(8f32, &mut notes);
    println!("Notes: {:?}\n", notes);
    add_note(1f32, &mut notes);
    add_note(2f32, &mut notes);
    add_note(3f32, &mut notes);
    add_note(4f32, &mut notes);

    println!("Notes: {:?} | Notes len: {:?}\n", notes, notes.len());

    match access_pos(1, &mut notes) {
        None => println!("Note not found\n"),
        Some(note) => println!("Note found: {:?}", note),
    }

    match get_latest_and_pop(&mut notes) {
        None => println!("Note not found\n"),
        Some(last_note) => println!("Last note: {:?}\n", last_note),
    }

    println!("Notes: {:?} | Notes len: {:?}\n", notes, notes.len());

    loop_for_vec(&mut notes);
    println!("\nNotes: {:?} | Notes len: {:?}\n", notes, notes.len());
    loop_while_vec(&mut notes);
    println!("\nNotes: {:?} | Notes len: {:?}\n", notes, notes.len());

}

fn add_note(note: f32, notes: &mut Vec<f32>) {
    notes.push(note);
}

fn access_pos(position: usize, notes: &mut Vec<f32>) -> Option<&f32> {
    return notes.get(position);
}

fn get_latest_and_pop(notes: &mut Vec<f32>) -> Option<f32> {
    return notes.pop();
}

fn loop_while_vec(notes: &mut Vec<f32>) {
    while let Some(note) = notes.pop() {
        println!("Note {:?}", note);
    }
}

fn loop_for_vec(notes: &mut Vec<f32>) {
    for note in notes {
        println!("Note {:?}", note);
    }
}