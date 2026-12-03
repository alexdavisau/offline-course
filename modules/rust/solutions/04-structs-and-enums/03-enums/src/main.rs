// Define the enum Disk and the function disk_state here, above main.
#[derive(Debug)]
enum Disk {
    Fine,
    Low(u32),
    Full,
}

fn disk_state(free_mb: u32) -> Disk {
    if free_mb == 0 {
        Disk::Full
    } else if free_mb < 1000 {
        Disk::Low(free_mb)
    } else {
        Disk::Fine
    }
}

fn main() {
    println!("{:?}", disk_state(8000));
    println!("{:?}", disk_state(350));
    println!("{:?}", disk_state(0));
}
