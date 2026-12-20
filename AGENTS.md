# Cách làm việc tại Cockroach

Hướng dẫn dành cho agent nếu lập trình ở đây. Những tính năng có trong game và cách chơi nằm ở README.md, cấu trúc bên trong nằm ở architecture.md,  đây là những thứ cần biết trước khi thay đổi thứ gì.

Cockroach là một audio game dành cho người mù, mọi thứ đều được nghe, điều khiển bằng bàn phím, và hoạt động với screen reader. Tính năng mới được đọc to, có âm thanh riêng, hoạt động chỉ với bàn phím, dành cho main char thuộc cả hai giới tính. Ngôn ngữ của project gồm mã nguồn, chú thích, tài liệu, commit đều là tiếng Việt.

## Môi trường

- Rust

- Windows 11 64 BIT

## Quy chuẩn code

- Nội dung nằm trong json, logic nằm trong mã nguồn, con số, câu thoại và danh sách nằm trong data/text/*.json.
- Không được file code nào vượt quá 2000 dòng code, khi đã vượt thì không được phình thêm.
- Để sửa gì đó trong file lớn đã vượt, hãy tách bớt sang mô đun khác trước.
- Luật lệ, cảnh sát, hình phạt và phong tục là của game; không dùng quốc gia hay thương hiệu có thật.

## Nguyên tắc dành cho AI coding qua GitHub API

- Nhận yêu cầu, đặc tả từ main dev. Phải hiểu rõ yêu cầu, đặc tả; nếu không rõ phải hỏi lại, không tự đoán ý.
- Quét thư mục project và đọc các file liên quan trước khi sửa.
- Chọn giải pháp phù hợp với kiến trúc hiện tại; không làm mất nội dung không liên quan.
- Làm việc trực tiếp trên nhánh main. Gom các thay đổi liên quan thành một commit, tuân thủ Conventional Commits.
- Có thể tham khảo từ dự án 
[này.](https://github.com/Think24h/PuertoBravo.git)