# 异步与协程

cici 的异步写法不依赖 tokio，而是每帧推进一次的协作式协程。`next_frame().await` 会暂停当前任务，等待下一帧继续执行；绘制、输入、时间仍然使用全局函数。

## 写法一：async main

`#[cici::main]` 适合从零开始写一个异步主循环。宏会把 async 主体作为协程启动，可选参数是窗口标题。

```rust
use cici::*;

#[cici::main("async main")]
async fn main() {
    let mut t = 0.0;

    loop {
        t += dt();

        clear_background(hex(0x0b1020));
        draw_circle(
            screen_width() * 0.5 + (t * 2.0).cos() * 160.0,
            screen_height() * 0.5 + (t * 2.0).sin() * 100.0,
            36.0,
            ORANGE,
        );
        draw_text("async main", 24.0, 24.0, 32.0, WHITE);

        next_frame().await;
    }
}
```

`async fn main` 不能带参数或返回值。需要完整自定义 `Config` 时，使用下面的写法二。

## 写法二：run + coroutine::start

在已有的 `cici::run` / `run_with` 闭包里启动协程。闭包每帧都会执行，所以要用一个标志确保只启动一次：

```rust
use cici::*;

fn main() {
    let mut started = false;

    cici::run(move || {
        if !started {
            started = true;

            coroutine::start(async {
                let mut t = 0.0;

                loop {
                    t += dt();

                    clear_background(hex(0x0b1020));
                    draw_circle(
                        screen_width() * 0.5 + (t * 2.0).cos() * 160.0,
                        screen_height() * 0.5 + (t * 2.0).sin() * 100.0,
                        36.0,
                        ORANGE,
                    );
                    draw_text("coroutine", 24.0, 24.0, 32.0, WHITE);

                    next_frame().await;
                }
            });
        }
    });
}
```

`coroutine::start` 可以多次调用，用来同时运行过场、计时、分批加载等任务。`coroutine::active_count()` 返回当前协程数量。

## 异步加载资源

```rust
use cici::*;

#[cici::main("load texture")]
async fn main() {
    let texture = load_texture_async("assets/player.png").await.unwrap();

    loop {
        clear_background(BLACK);
        draw_texture(&texture, 100.0, 100.0, WHITE);
        next_frame().await;
    }
}
```

可用的异步加载函数：

- `load_texture_async`
- `load_font_async`
- `load_sound_async`
- `load_music_async`
- `load_file_async`
- `load_string_async`

浏览器端使用真正的异步网络请求；桌面端当前的异步文件读取可能会立即完成。耗时 CPU 计算不要直接塞进协程，应该分帧执行或放到后台线程。

## 注意事项

- `next_frame().await` 只是让出当前帧，不会阻塞窗口事件循环。
- 不要在协程里写没有 `await` 的死循环，否则会卡住整个应用。
- 协程任务在主线程运行，适合顺序流程，不适合长时间阻塞操作。

## 日期

```rust
let seconds = date::now();     // Unix 时间，秒
let utc = date::now_utc();
```
