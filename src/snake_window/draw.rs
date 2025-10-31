use piston_window::rectangle::Shape;
use piston_window::types::Color;
use piston_window::{rectangle, Context, DrawState, G2d, Rectangle};

/// 定义块的默认大小（初始窗口大小计算用）
const BLOCK_SIZE: f64 = 20.0;

/// 将 i32 转为 f64
pub fn to_coord(game_coord: i32) -> f64 {
    (game_coord as f64) * BLOCK_SIZE
}

/// 将 i32 转为 u32
pub fn to_coord_u32(game_coord: i32) -> u32 {
    to_coord(game_coord) as u32
}

/// 使用给定块大小将 i32 转为 f64（用于自适应缩放绘制）
pub fn to_coord_with_size(game_coord: i32, block_size: f64) -> f64 {
    (game_coord as f64) * block_size
}

/// 使用给定块大小与像素偏移将 i32 转为 f64
pub fn to_coord_with_size_offset(game_coord: i32, block_size: f64, offset: f64) -> f64 {
    (game_coord as f64) * block_size + offset
}

/// 块图形绘制
/// * shape : piston_window::rectangle::Shape
pub fn draw_block(color: Color, shape: Shape, x: i32, y: i32, con: &Context, g: &mut G2d) {
    let rec = Rectangle::new(color).color(color).shape(shape);
    let gui_x = to_coord(x);
    let gui_y = to_coord(y);
    let rectangle = [gui_x, gui_y, BLOCK_SIZE, BLOCK_SIZE];
    rec.draw(rectangle, &DrawState::default(), con.transform, g)
}

/// 块图形绘制（可变块大小）
pub fn draw_block_with_size(
    color: Color,
    shape: Shape,
    x: i32,
    y: i32,
    con: &Context,
    g: &mut G2d,
    block_size: f64,
) {
    let rec = Rectangle::new(color).color(color).shape(shape);
    let gui_x = to_coord_with_size(x, block_size);
    let gui_y = to_coord_with_size(y, block_size);
    let rectangle = [gui_x, gui_y, block_size, block_size];
    rec.draw(rectangle, &DrawState::default(), con.transform, g)
}

/// 块图形绘制（可变块大小与偏移）
pub fn draw_block_with_size_offset(
    color: Color,
    shape: Shape,
    x: i32,
    y: i32,
    con: &Context,
    g: &mut G2d,
    block_size: f64,
    offset_x: f64,
    offset_y: f64,
) {
    let rec = Rectangle::new(color).color(color).shape(shape);
    let gui_x = to_coord_with_size_offset(x, block_size, offset_x);
    let gui_y = to_coord_with_size_offset(y, block_size, offset_y);
    let rectangle = [gui_x, gui_y, block_size, block_size];
    rec.draw(rectangle, &DrawState::default(), con.transform, g)
}

/// 长方形区域绘制
pub fn draw_rectangle(
    color: Color,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    con: &Context,
    g: &mut G2d,
) {
    let gui_x = to_coord(x);
    let gui_y = to_coord(y);
    let width = to_coord(width);
    let height = to_coord(height);
    rectangle(color, [gui_x, gui_y, width, height], con.transform, g);
}

/// 长方形区域绘制（可变块大小）
pub fn draw_rectangle_with_size(
    color: Color,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    con: &Context,
    g: &mut G2d,
    block_size: f64,
) {
    let gui_x = to_coord_with_size(x, block_size);
    let gui_y = to_coord_with_size(y, block_size);
    let width = to_coord_with_size(width, block_size);
    let height = to_coord_with_size(height, block_size);
    rectangle(color, [gui_x, gui_y, width, height], con.transform, g);
}

/// 长方形区域绘制（可变块大小与偏移）
pub fn draw_rectangle_with_size_offset(
    color: Color,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    con: &Context,
    g: &mut G2d,
    block_size: f64,
    offset_x: f64,
    offset_y: f64,
) {
    let gui_x = to_coord_with_size_offset(x, block_size, offset_x);
    let gui_y = to_coord_with_size_offset(y, block_size, offset_y);
    let width = to_coord_with_size(width, block_size);
    let height = to_coord_with_size(height, block_size);
    rectangle(color, [gui_x, gui_y, width, height], con.transform, g);
}
