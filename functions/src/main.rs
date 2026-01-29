fn main() {
    another_function();
    another_function_var(5);
    print_labeled_measurement(15, 'L');
}

fn another_function() {
    println!("The value of var is not defined yet");
}

fn another_function_var(var: i32) {
    println!("The value of var is : {var}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    print!("The measurement is: {value}{unit_label}");
}
