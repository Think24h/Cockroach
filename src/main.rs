use std::error::Error;
use std::sync::mpsc;
use std::thread;

use tts::Tts;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let main_window = MainWindow::new()?;
    let (tts_gui, tts_nhan) = mpsc::channel::<String>();

    let luong_tts = thread::spawn(move || {
        let mut bo_doc = match Tts::default() {
            Ok(bo_doc) => bo_doc,
            Err(loi) => {
                eprintln!("Không thể khởi tạo TTS: {loi}");
                return;
            }
        };

        for noi_dung in tts_nhan {
            if let Err(loi) = bo_doc.speak(&noi_dung, true) {
                eprintln!("Không thể đọc nội dung: {loi}");
            }
        }
    });

    let tts_dieu_huong = tts_gui.clone();
    main_window.on_selection_changed(move |lua_chon| {
        let ten_muc = match lua_chon {
            0 => "Ván chơi mới",
            1 => "Thoát",
            _ => return,
        };

        if let Err(loi) = tts_dieu_huong.send(ten_muc.to_string()) {
            eprintln!("Không thể gửi nội dung đến TTS: {loi}");
        }
    });

    main_window.on_exit_requested(|| {
        let _ = slint::quit_event_loop();
    });

    main_window.run()?;

    drop(main_window);
    drop(tts_gui);
    let _ = luong_tts.join();

    Ok(())
}
