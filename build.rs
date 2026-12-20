fn main() {
    slint_build::compile("src/ui/menu.slint")
        .expect("Không thể biên dịch giao diện Slint");
}
