use piston_window::types::Color;
use piston_window::{
    clear, text, Button, Glyphs, MouseCursorEvent, PistonWindow, PressEvent, TextureSettings,
    Transformed, UpdateEvent, WindowSettings,
};

mod snake_game;
mod snake_snake;
mod snake_window;

use crate::snake_game::game::Game;
use snake_window::draw::to_coord_u32;

/// 定义背景颜色
const BACK_COLOR: Color = [0.5, 0.5, 0.5, 1.0];

fn main() {
    // 定义窗口大小的参数（游戏区宽高）
    let (width, height) = (30, 30);
    // 右侧 UI 区域占用的列数（用于显示分数等信息），不计入游戏区域
    let ui_cols: i32 = 8;

    // 定义游戏窗口
    let mut window: PistonWindow =
        WindowSettings::new("Snake", [to_coord_u32(width + ui_cols), to_coord_u32(height)])
            .exit_on_esc(true)
            .build()
            .unwrap();

    // 创建游戏
    let mut game = Game::new(width, height);

    // 加载系统字体（Windows 常见路径），失败则不显示文字
    fn try_load_font(window: &mut PistonWindow) -> Option<Glyphs> {
        let candidates = vec![
            "C:/Windows/Fonts/arial.ttf",
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/consola.ttf",
        ];
        for path in candidates {
            if let Ok(g) = window.load_font(path) { return Some(g); }
        }
        None
    }
    let mut glyphs_opt: Option<Glyphs> = try_load_font(&mut window);

    // 监听窗口输入内容
    while let Some(event) = window.next() {
        // 监听用户输入
        if let Some(btn) = event.press_args() {
            match btn {
                Button::Keyboard(key) => game.key_pressed(key),
                Button::Mouse(_mouse_btn) => game.mouse_click(),
                _ => {}
            }
        }

        // 监听鼠标移动（记录像素坐标）
        if let Some([x, y]) = event.mouse_cursor_args() {
            game.mouse_move(x, y);
        }

        // 清理当前窗口内容，并重新绘制游戏内容
        window.draw_2d(&event, |c, g, _| {
            clear(BACK_COLOR, g);
            game.draw(&c, g)
        });

        // 额外：在开始界面上绘制英文字母提示
        if !game.is_started() {
            if let Some(ref mut glyphs) = glyphs_opt {
                window.draw_2d(&event, |c, g, device| {
                    let white = [1.0, 1.0, 1.0, 1.0];
                    let scale = 16;
                    let line = "start game 1";
                    // 居中位置（像素）
                    let px_w = to_coord_u32(width + 8) as f64;
                    let px_h = to_coord_u32(height) as f64;
                    let x = px_w * 0.5 - 90.0;
                    let y = px_h * 0.5;
                    let _ = text::Text::new_color(white, scale)
                        .draw(line, glyphs, &c.draw_state, c.transform.trans(x, y), g);
                    // 刷新字形缓存，确保整行文字显示
                    glyphs.factory.encoder.flush(device);
                });
            }
        }

        // 更新游戏数据
        event.update(|arg| {
            game.update(arg.dt);
        });
    }
}
