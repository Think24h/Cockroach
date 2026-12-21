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

#[derive(Clone, Copy)]
enum AmThanhMenu {
    DiChuyen,
    Bien,
    XacNhan,
    QuayLai,
}

fn thu_muc_am_thanh() -> Result<PathBuf, Box<dyn Error>> {
    let thu_muc_thuc_thi = std::env::current_exe()?;
    let thu_muc_thuc_thi = thu_muc_thuc_thi
        .parent()
        .ok_or("Không xác định được thư mục chứa tệp thực thi")?;

    Ok(thu_muc_thuc_thi.join("asset").join("sound").join("menu"))
}

fn phat_hieu_ung_menu(nhan_am_thanh: Receiver<AmThanhMenu>) {
    let mut quan_ly_am_thanh =
        match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(quan_ly) => quan_ly,
            Err(loi) => {
                eprintln!("Không thể khởi tạo hệ thống âm thanh hiệu ứng: {loi}");
                return;
            }
        };

    let thu_muc_am_thanh = match thu_muc_am_thanh() {
        Ok(duong_dan) => duong_dan,
        Err(loi) => {
            eprintln!("Không thể xác định thư mục âm thanh menu: {loi}");
            return;
        }
    };

    while let Ok(hieu_ung) = nhan_am_thanh.recv() {
        let ten_tep = match hieu_ung {
            AmThanhMenu::DiChuyen => "menu_mover.flac",
            AmThanhMenu::Bien => "menu_borde.flac",
            AmThanhMenu::XacNhan => "menu_ok.flac",
            AmThanhMenu::QuayLai => "menu_atras.flac",
        };

        let duong_dan = thu_muc_am_thanh.join(ten_tep);
        let du_lieu_am_thanh = match StreamingSoundData::from_file(&duong_dan) {
            Ok(du_lieu) => du_lieu,
            Err(loi) => {
                eprintln!("Không thể tải âm thanh {}: {loi}", duong_dan.display());
                continue;
            }
        };

        let mut am_thanh = match quan_ly_am_thanh.play(du_lieu_am_thanh) {
            Ok(am_thanh) => am_thanh,
            Err(loi) => {
                eprintln!("Không thể phát âm thanh {}: {loi}", duong_dan.display());
                continue;
            }
        };

        while am_thanh.state() != PlaybackState::Stopped {
            if let Some(loi) = am_thanh.pop_error() {
                eprintln!("Lỗi giải mã âm thanh {}: {loi:?}", duong_dan.display());
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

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
                thread::sleep(Duration::from_millis(100));
                continue;
            }
        };

        let mut am_thanh = match quan_ly_am_thanh.play(du_lieu_nhac) {
            Ok(am_thanh) => am_thanh,
            Err(loi) => {
                eprintln!("Không thể phát nhạc menu: {loi}");
                chi_so_nhac = (chi_so_nhac + 1) % 4;
                thread::sleep(Duration::from_millis(100));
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
    let (hieu_ung_gui, hieu_ung_nhan) = mpsc::channel::<AmThanhMenu>();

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

    let luong_hieu_ung = thread::spawn(move || {
        phat_hieu_ung_menu(hieu_ung_nhan);
    });

    let tts_dieu_huong = tts_gui.clone();
    let hieu_ung_dieu_huong = hieu_ung_gui.clone();
    let mut lua_chon_truoc = 0;
    let mut da_den_bien_danh_sach = false;

    main_window.on_selection_changed(move |lua_chon| {
        let dang_o_bien = lua_chon == 0 || lua_chon == 1;

        let hieu_ung = if lua_chon == lua_chon_truoc {
            AmThanhMenu::Bien
        } else if dang_o_bien && da_den_bien_danh_sach {
            AmThanhMenu::Bien
        } else {
            AmThanhMenu::DiChuyen
        };

        if lua_chon != lua_chon_truoc {
            da_den_bien_danh_sach = dang_o_bien;
            lua_chon_truoc = lua_chon;
        }

        if let Err(loi) = hieu_ung_dieu_huong.send(hieu_ung) {
            eprintln!("Không thể gửi hiệu ứng âm thanh menu: {loi}");
        }

        let ten_muc = match lua_chon {
            0 => "Ván chơi mới",
            1 => "Thoát",
            _ => return,
        };

        if let Err(loi) = tts_dieu_huong.send(ten_muc.to_string()) {
            eprintln!("Không thể gửi nội dung đến TTS: {loi}");
        }
    });

    let hieu_ung_xac_nhan = hieu_ung_gui.clone();
    main_window.on_selection_confirmed(move || {
        if let Err(loi) = hieu_ung_xac_nhan.send(AmThanhMenu::XacNhan) {
            eprintln!("Không thể gửi hiệu ứng xác nhận: {loi}");
        }
    });

    let hieu_ung_quay_lai = hieu_ung_gui.clone();
    main_window.on_back_requested(move || {
        if let Err(loi) = hieu_ung_quay_lai.send(AmThanhMenu::QuayLai) {
            eprintln!("Không thể gửi hiệu ứng quay lại: {loi}");
        }
    });

    main_window.on_exit_requested(|| {
        let _ = slint::quit_event_loop();
    });

    main_window.run()?;

    drop(main_window);
    drop(tts_gui);
    drop(nhac_gui);
    drop(hieu_ung_gui);

    let _ = luong_tts.join();
    let _ = luong_nhac.join();
    let _ = luong_hieu_ung.join();

    Ok(())
}
