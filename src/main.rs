use std::error::Error;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend, Decibels, Tween,
    sound::{
        PlaybackState,
        streaming::StreamingSoundData,
    },
};
use tts::Tts;

slint::include_modules!();

fn phat_nhac_menu(dung_nhac: Receiver<()>) {
    let mut quan_ly_am_thanh =
        match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(quan_ly) => quan_ly,
            Err(loi) => {
                eprintln!("Không thể khởi tạo hệ thống âm thanh: {loi}");
                return;
            }
        };

    let thu_muc_thuc_thi = match std::env::current_exe() {
        Ok(duong_dan) => duong_dan
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".")),
        Err(loi) => {
            eprintln!("Không thể xác định thư mục tệp thực thi: {loi}");
            return;
        }
    };

    let mut chi_so_nhac = rand::random_range(0..4);

    loop {
        match dung_nhac.try_recv() {
            Ok(()) | Err(TryRecvError::Disconnected) => return,
            Err(TryRecvError::Empty) => {}
        }

        let duong_dan_nhac = thu_muc_thuc_thi
            .join("asset")
            .join("music")
            .join("menu")
            .join(format!("menu_{}.mp3", chi_so_nhac + 1));

        let du_lieu_nhac = match StreamingSoundData::from_file(&duong_dan_nhac) {
            Ok(du_lieu) => du_lieu.volume(Decibels(-6.0206)),
            Err(loi) => {
                eprintln!(
                    "Không thể tải nhạc menu {}: {loi}",
                    duong_dan_nhac.display()
                );
                chi_so_nhac = (chi_so_nhac + 1) % 4;
                continue;
            }
        };

        let mut am_thanh = match quan_ly_am_thanh.play(du_lieu_nhac) {
            Ok(am_thanh) => am_thanh,
            Err(loi) => {
                eprintln!("Không thể phát nhạc menu: {loi}");
                chi_so_nhac = (chi_so_nhac + 1) % 4;
                continue;
            }
        };

        loop {
            match dung_nhac.try_recv() {
                Ok(()) | Err(TryRecvError::Disconnected) => {
                    am_thanh.stop(Tween::default());
                    return;
                }
                Err(TryRecvError::Empty) => {}
            }

            if let Some(loi) = am_thanh.pop_error() {
                eprintln!("Lỗi giải mã nhạc menu: {loi:?}");
            }

            if am_thanh.state() == PlaybackState::Stopped {
                break;
            }

            thread::sleep(Duration::from_millis(100));
        }

        chi_so_nhac = (chi_so_nhac + 1) % 4;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let main_window = MainWindow::new()?;
    let (tts_gui, tts_nhan) = mpsc::channel::<String>();
    let (nhac_gui, nhac_nhan) = mpsc::channel::<()>();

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

    let luong_nhac = thread::spawn(move || {
        phat_nhac_menu(nhac_nhan);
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
    drop(nhac_gui);

    let _ = luong_tts.join();
    let _ = luong_nhac.join();

    Ok(())
}
