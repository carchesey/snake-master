use crate::snake_snake::snake::{Direction, Snake};
use crate::snake_window::draw::{draw_block, draw_rectangle};
use piston_window::rectangle::Shape;
use piston_window::types::Color;
use piston_window::{Context, G2d, Key};
use rand::{thread_rng, Rng};

/// 食物颜色
const FOOD_COLOR: Color = [255.0, 0.0, 255.0, 1.0];
/// 上边框颜色
const T_BORDER_COLOR: Color = [0.0000, 0.5, 0.5, 0.6];
/// 下边框颜色
const B_BORDER_COLOR: Color = [0.0000, 0.5, 0.5, 0.6];
/// 左边框颜色
const L_BORDER_COLOR: Color = [0.0000, 0.5, 0.5, 0.6];
/// 右边框颜色
const R_BORDER_COLOR: Color = [0.0000, 0.5, 0.5, 0.6];

///游戏结束颜色
const GAMEOVER_COLOR: Color = [0.90, 0.00, 0.00, 0.5];

/// 初始移动周期（秒）
const MOVING_PERIOD: f64 = 0.3;
/// 最小移动周期（加速上限，不能过快）
const MIN_MOVING_PERIOD: f64 = 0.12;
/// 加速间隔（每隔多少秒加快一次）
const SPEED_INTERVAL: f64 = 8.0;
/// 每次加速减少的周期时长
const SPEED_STEP: f64 = 0.02;
/// 冲刺双击判定时间窗
const DASH_WINDOW: f64 = 0.3;
/// 冲刺冷却时间
const DASH_COOLDOWN: f64 = 2.0;
/// 冲刺步数
const DASH_STEPS: i32 = 3;
/// 计分器颜色
const SCORE_COLOR: Color = [1.0, 1.0, 1.0, 1.0];
/// 右侧 UI 区域的列宽（需要与 main.rs 中 ui_cols 保持一致）
const SCORE_UI_COLS: i32 = 8;
/// 障碍物颜色（纯红）
const OBSTACLE_COLOR: Color = [1.0, 0.0, 0.0, 1.0];
/// 每局障碍物数量
const OBSTACLE_COUNT: usize = 7;

/// 游戏主体
#[derive(Debug)]
pub struct Game {
    /// 蛇的主体
    snake: Snake,
    /// 食物是否存在
    food_exists: bool,
    /// 食物x坐标
    food_x: i32,
    /// 食物y坐标
    food_y: i32,
    /// 游戏的宽
    width: i32,
    /// 游戏的高
    height: i32,
    /// 游戏是否结束
    game_over: bool,
    /// 等待时间
    waiting_time: f64,
    /// 是否暂停
    game_pause: bool,
    /// 总流逝时间（用于双击/冷却判定）
    elapsed_time: f64,
    /// 上一次方向键
    last_tap_dir: Option<Direction>,
    /// 上一次方向键时间
    last_tap_time: f64,
    /// 冲刺冷却到期时间
    dash_cooldown_until: f64,
    /// 分数
    score: u32,
    /// 障碍物列表
    obstacles: Vec<(i32, i32)>,
    /// 是否已经开始游戏（用于开始界面）
    game_started: bool,
    /// 当前鼠标像素坐标（用于按钮点击判断）
    cursor_x: f64,
    cursor_y: f64,
    /// 当前移动周期（可变，用于加速）
    moving_period: f64,
    /// 加速计时器
    speed_timer: f64,
}

impl Game {
    /// 是否已开始（供外部决定是否绘制开始提示用）
    pub fn is_started(&self) -> bool { self.game_started }
    /// 初始化游戏数据
    pub fn new(width: i32, height: i32) -> Game {
        let mut game = Game {
            snake: Snake::new(2, 2),
            food_exists: true,
            food_x: 6,
            food_y: 4,
            width,
            height,
            game_over: false,
            waiting_time: 0.0,
            game_pause: false,
            elapsed_time: 0.0,
            last_tap_dir: None,
            last_tap_time: -1.0,
            dash_cooldown_until: 0.0,
            score: 0,
            obstacles: Vec::new(),
            game_started: false,
            cursor_x: 0.0,
            cursor_y: 0.0,
            moving_period: MOVING_PERIOD,
            speed_timer: 0.0,
        };
        game.generate_obstacles();
        game
    }

    /// 对外暴露的控制方法
    pub fn key_pressed(&mut self, key: Key) {
        // 开始界面：按数字键 1 启动游戏
        if !self.game_started {
            match key {
                Key::D1 => { self.game_started = true; }
                Key::R => self.restart(),
                _ => {}
            }
            return;
        }

        // 输入 R 快速重新游戏
        if key == Key::R {
            self.restart()
        }

        if self.game_over {
            return;
        }

        let dir = match key {
            Key::Up => Some(Direction::Up),
            Key::Down => Some(Direction::Down),
            Key::Left => Some(Direction::Left),
            Key::Right => Some(Direction::Right),
            Key::P => {
                // 输入 P 暂停/启动游戏
                self.game_pause = !self.game_pause;
                None
            }
            _ => None,
        };

        if let Some(d) = dir {
            // 如果输入方向为当前方向的相反方向，不做任何处理
            if d == self.snake.head_direction().opposite() {
                return;
            }

            // 双击冲刺判断与冷却
            let now = self.elapsed_time;
            let is_double_tap = self.last_tap_dir == Some(d) && (now - self.last_tap_time) <= DASH_WINDOW;
            let can_dash = now >= self.dash_cooldown_until;

            if is_double_tap && can_dash && !self.game_pause {
                self.perform_dash(d);
                self.dash_cooldown_until = now + DASH_COOLDOWN;
                self.last_tap_dir = None; // 防止连锁触发
                return;
            } else {
                self.last_tap_dir = Some(d);
                self.last_tap_time = now;
            }
        }

        // 如果为有效输入，直接刷新蛇的方向
        self.update_snake(dir);
    }

    /// 是否吃到了果子
    fn check_eating(&mut self) {
        let (head_x, head_y) = self.snake.head_position();
        if self.food_exists && self.food_x == head_x && self.food_y == head_y {
            self.food_exists = false;
            self.snake.restore_tail();
            self.score += 1;
        }
    }

    /// 对外暴露的游戏绘制
    pub fn draw(&self, con: &Context, g: &mut G2d) {
        // 固定大小绘制（不自适应缩放）
        self.snake.draw(con, g);
        if self.food_exists {
            draw_block(
                FOOD_COLOR,
                Shape::Round(8.0, 16),
                self.food_x,
                self.food_y,
                con,
                g,
            );
        }

        // 绘制障碍物
        for &(ox, oy) in &self.obstacles {
            draw_block(
                OBSTACLE_COLOR,
                Shape::Round(6.0, 8),
                ox,
                oy,
                con,
                g,
            );
        }

        // 上边框
        draw_rectangle(T_BORDER_COLOR, 0, 0, self.width, 1, con, g);
        // 下边框
        draw_rectangle(B_BORDER_COLOR, 0, self.height - 1, self.width, 1, con, g);
        // 左边框
        draw_rectangle(L_BORDER_COLOR, 0, 1, 1, self.height - 2, con, g);
        // 右边框
        draw_rectangle(R_BORDER_COLOR, self.width - 1, 1, 1, self.height - 2, con, g);

        // 右侧阿拉伯数字计分（七段数码管样式，右对齐显示）
        self.draw_score_digits(con, g);

        // 如果游戏失败 绘制游戏失败画面
        if self.game_over {
            draw_rectangle(GAMEOVER_COLOR, 0, 0, self.width, self.height, con, g);
        }

        // 开始界面覆盖（未开始时显示）
        if !self.game_started {
            self.draw_start_screen(con, g);
        }
    }

    /// 对外暴露的游戏更新入口
    pub fn update(&mut self, delta_time: f64) {
        // 未开始或暂停/结束时，不执行推进
        if !self.game_started || self.game_pause || self.game_over {
            return;
        }

        // 增加游戏的等待时间
        self.waiting_time += delta_time;
        // 累积总时间（用于双击/冷却）
        self.elapsed_time += delta_time;

        if !self.food_exists {
            self.add_food()
        }

        // 加速计时与阈值控制
        self.speed_timer += delta_time;
        if self.speed_timer >= SPEED_INTERVAL {
            self.speed_timer = 0.0;
            if self.moving_period > MIN_MOVING_PERIOD {
                self.moving_period = (self.moving_period - SPEED_STEP).max(MIN_MOVING_PERIOD);
            }
        }

        if self.waiting_time > self.moving_period {
            self.update_snake(None)
        }
    }

    /// 在右侧绘制七段数码管风格的分数字符（右对齐）
    fn draw_score_digits(&self, con: &Context, g: &mut G2d) {
        // 每个数字的网格宽高与间距（单位：格）
        let digit_w: i32 = 3; // 横段长度
        let _digit_h: i32 = 5; // 总高度（包含上下横段和中横段位置）
        let space: i32 = 1;   // 数字间距

        // 将分数转字符串，至少显示 0
        let score_str = self.score.to_string();
        let num_digits = score_str.len() as i32;

        // 在右侧 UI 区域内右对齐显示（UI 区域为 [self.width .. self.width+SCORE_UI_COLS)）
        let total_w = num_digits * digit_w + (num_digits - 1) * space;
        let ui_left = self.width; // 紧贴游戏右边框外一列开始
        let ui_right = self.width + SCORE_UI_COLS - 1; // UI 区域最右边格
        let start_x = (ui_right - total_w + 1).max(ui_left);
        let base_y = 2; // 距离顶部内边 2 格

        for (i, ch) in score_str.chars().enumerate() {
            let x = start_x + i as i32 * (digit_w + space);
            self.draw_digit(ch, x, base_y, con, g);
        }
    }

    /// 绘制单个数字（七段）到以 (x, y) 为左上角的 3x5 区域。
    fn draw_digit(&self, ch: char, x: i32, y: i32, con: &Context, g: &mut G2d) {
        // 段位命名：a 顶部，b 右上，c 右下，d 底部，e 左下，f 左上，g 中部
        // 每段用若干个格子的长条表示，粗细为 1 格。
        let a = 0b0000001; // 仅占位，实际用掩码数组
        let _ = a; // 避免未使用警告（仅占位说明）

        // 数字到段位掩码映射：bit 顺序 [a,b,c,d,e,f,g] -> 从最低位开始到最高位或反之
        // 这里采用从最高位到最低位：a(6), b(5), c(4), d(3), e(2), f(1), g(0)
        fn mask_for_digit(d: char) -> u8 {
            match d {
                '0' => 0b1111110, // a b c d e f
                '1' => 0b0110000, // b c
                '2' => 0b1101101, // a b g e d
                '3' => 0b1111001, // a b g c d
                '4' => 0b0110011, // f g b c
                '5' => 0b1011011, // a f g c d
                '6' => 0b1011111, // a f g e c d
                '7' => 0b1110000, // a b c
                '8' => 0b1111111, // all
                '9' => 0b1111011, // a b c d f g
                _ => 0,
            }
        }

        let m = mask_for_digit(ch);

        // 段绘制帮助：使用 draw_rectangle 画长条
        let draw_h = |xx: i32, yy: i32, len: i32, con: &Context, g: &mut G2d| {
            draw_rectangle(SCORE_COLOR, xx, yy, len, 1, con, g);
        };
        let draw_v = |xx: i32, yy: i32, len: i32, con: &Context, g: &mut G2d| {
            draw_rectangle(SCORE_COLOR, xx, yy, 1, len, con, g);
        };

        // a: 顶部水平条 (x .. x+2, y)
        if (m & 0b1000000) != 0 { draw_h(x, y, 3, con, g); }
        // b: 右上垂直条 (x+2, y+1 .. y+2)
        if (m & 0b0100000) != 0 { draw_v(x + 2, y + 1, 2, con, g); }
        // c: 右下垂直条 (x+2, y+3 .. y+4)
        if (m & 0b0010000) != 0 { draw_v(x + 2, y + 3, 2, con, g); }
        // d: 底部水平条 (x .. x+2, y+4)
        if (m & 0b0001000) != 0 { draw_h(x, y + 4, 3, con, g); }
        // e: 左下垂直条 (x, y+3 .. y+4)
        if (m & 0b0000100) != 0 { draw_v(x, y + 3, 2, con, g); }
        // f: 左上垂直条 (x, y+1 .. y+2)
        if (m & 0b0000010) != 0 { draw_v(x, y + 1, 2, con, g); }
        // g: 中部水平条 (x .. x+2, y+2)
        if (m & 0b0000001) != 0 { draw_h(x, y + 2, 3, con, g); }
    }

    /// 生成障碍物（避免出生点附近、蛇身、边框、食物、重复）
    fn generate_obstacles(&mut self) {
        self.obstacles.clear();
        let mut rng = thread_rng();

        let mut attempts = 0;
        while self.obstacles.len() < OBSTACLE_COUNT && attempts < 10_000 {
            attempts += 1;
            let x = rng.gen_range(1..self.width - 1);
            let y = rng.gen_range(1..self.height - 1);

            if self.is_near_spawn(x, y) {
                continue;
            }
            if self.snake.over_tail(x, y) {
                continue;
            }
            if self.food_exists && x == self.food_x && y == self.food_y {
                continue;
            }
            if self.obstacles.iter().any(|&(ox, oy)| ox == x && oy == y) {
                continue;
            }
            self.obstacles.push((x, y));
        }
    }

    /// 是否靠近出生点（避免在蛇出生附近生成障碍物）
    fn is_near_spawn(&self, x: i32, y: i32) -> bool {
        // 蛇初始位于 (4,2),(3,2),(2,2) 朝右，这里以 (3,2) 为中心，曼哈顿距离<=3 视为靠近
        let cx = 3;
        let cy = 2;
        (x - cx).abs() + (y - cy).abs() <= 3
    }

    /// 添加果子
    fn add_food(&mut self) {
        let mut rng = thread_rng();

        let mut new_x = rng.gen_range(1..self.width - 1);
        let mut new_y = rng.gen_range(1..self.height - 1);

        while self.snake.over_tail(new_x, new_y)
            || self.obstacles.iter().any(|&(ox, oy)| ox == new_x && oy == new_y)
        {
            new_x = rng.gen_range(1..self.width - 1);
            new_y = rng.gen_range(1..self.height - 1);
        }
        self.food_x = new_x;
        self.food_y = new_y;
        self.food_exists = true;
    }

    /// 检查当前游戏蛇的生存状态，蛇自身碰撞检测、游戏边界碰撞检测
    fn check_if_snake_alive(&self, dir: Option<Direction>) -> bool {
        let (next_x, next_y) = self.snake.next_head(dir);

        if self.snake.over_tail(next_x, next_y) {
            return false;
        }

        // 障碍物碰撞
        if self.obstacles.iter().any(|&(ox, oy)| ox == next_x && oy == next_y) {
            return false;
        }

        next_x > 0 && next_y > 0 && next_x < self.width - 1 && next_y < self.height - 1
    }

    /// 更新蛇的数据
    fn update_snake(&mut self, dir: Option<Direction>) {
        if self.game_pause {
            return;
        }
        if self.check_if_snake_alive(dir) {
            self.snake.move_forward(dir);
            self.check_eating();
        } else {
            self.game_over = true;
        }
        self.waiting_time = 0.0;
    }

    /// 冲刺：尝试快速向前推进多步
    fn perform_dash(&mut self, d: Direction) {
        for _ in 0..DASH_STEPS {
            if self.check_if_snake_alive(Some(d)) {
                self.snake.move_forward(Some(d));
                self.check_eating();
            } else {
                self.game_over = true;
                break;
            }
        }
        // 冲刺后重置移动等待
        self.waiting_time = 0.0;
    }

    /// 重置游戏
    fn restart(&mut self) {
        self.snake = Snake::new(2, 2);
        self.waiting_time = 0.0;
        self.food_exists = true;
        self.food_x = 6;
        self.food_y = 4;
        self.game_over = false;
        self.game_pause = false;
        self.elapsed_time = 0.0;
        self.last_tap_dir = None;
        self.last_tap_time = -1.0;
        self.dash_cooldown_until = 0.0;
        self.score = 0;
        self.generate_obstacles();
        self.game_started = false;
        self.moving_period = MOVING_PERIOD;
        self.speed_timer = 0.0;
    }

    /// 记录鼠标位置（像素）
    pub fn mouse_move(&mut self, x: f64, y: f64) {
        self.cursor_x = x;
        self.cursor_y = y;
    }

    /// 鼠标点击：若在开始界面且点击了按钮区域，则开始游戏
    pub fn mouse_click(&mut self) {
        // 点击不再启动游戏（需按数字键1）。保留方法以免事件处理报错。
    }

    /// 绘制“GAME START  PRESS 1”开始界面（像素块文字）
    fn draw_start_screen(&self, con: &Context, g: &mut G2d) {
        // 背景遮罩
        draw_rectangle([0.0, 0.0, 0.0, 0.5], 0, 0, self.width + SCORE_UI_COLS, self.height, con, g);
    }

    /// 使用 3x3 点阵绘制大写字母与数字，空格会产生半宽空白
    fn draw_text_blocks(&self, text: &str, x: i32, y: i32, con: &Context, g: &mut G2d) {
        let mut cx = x;
        for ch in text.chars() {
            if ch == ' ' {
                cx += 2; // 空格留白（半宽）
                continue;
            }
            self.draw_glyph_3x3(ch, cx, y, con, g);
            cx += 4; // 3 宽字形 + 1 间距
        }
    }

    /// 3x3 点阵字体，使用白色块绘制常用字符（G,A,M,E,S,T,R,P,1）
    fn draw_glyph_3x3(&self, ch: char, x: i32, y: i32, con: &Context, g: &mut G2d) {
        // 每个字符一个 3x3 掩码，'#' 为填充
        let pattern: [&str; 3] = match ch {
            'G' => ["###", "# #", "###"],
            'A' => ["###", "# #", "# #"],
            'M' => ["# #", "###", "# #"],
            'E' => ["###", "## ", "###"],
            'S' => ["###", "## ", "###"],
            'T' => ["###", " # ", " # "],
            'R' => ["## ", "###", "# #"],
            'P' => ["## ", "###", "#  "],
            '1' => [" # ", "## ", " # "],
            _ => ["   ", "   ", "   "],
        };

        for (dy, row) in pattern.iter().enumerate() {
            for (dx, c) in row.chars().enumerate() {
                if c != ' ' {
                    draw_block(SCORE_COLOR, Shape::Square, x + dx as i32, y + dy as i32, con, g);
                }
            }
        }
    }
}
