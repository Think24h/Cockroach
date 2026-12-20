use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn sao_chep_thu_muc(nguon: &Path, dich: &Path) -> io::Result<()> {
    fs::create_dir_all(dich)?;

    for muc in fs::read_dir(nguon)? {
        let muc = muc?;
        let duong_dan_nguon = muc.path();
        let duong_dan_dich = dich.join(muc.file_name());

        if muc.file_type()?.is_dir() {
            sao_chep_thu_muc(&duong_dan_nguon, &duong_dan_dich)?;
        } else if muc.file_type()?.is_file() {
            fs::copy(&duong_dan_nguon, &duong_dan_dich)?;
        }
    }

    Ok(())
}

fn main() {
    slint_build::compile("src/ui/menu.slint")
        .expect("Không thể biên dịch giao diện Slint");

    println!("cargo:rerun-if-changed=asset");

    let thu_muc_out = PathBuf::from(
        env::var_os("OUT_DIR").expect("Không tìm thấy thư mục OUT_DIR"),
    );
    let thu_muc_thuc_thi = thu_muc_out
        .ancestors()
        .nth(3)
        .expect("Không xác định được thư mục chứa tệp thực thi");

    sao_chep_thu_muc(Path::new("asset"), &thu_muc_thuc_thi.join("asset"))
        .expect("Không thể sao chép thư mục asset cạnh tệp thực thi");
}
