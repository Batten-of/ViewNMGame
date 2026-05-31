# JVM 调优引擎

ViewNMGame 内置了一套完整的 JVM 参数优化引擎，根据你的系统配置和游戏需求自动生成最优启动参数。

## 四种启动预设

| 预设 | 适用场景 | GC 选择 | FPS 上限 | 渲染距离 |
|------|---------|---------|---------|---------|
| **低配优化** | 低性能电脑 | G1GC | 120 | 6 |
| **高画质** | 高性能电脑 | ZGC (Java 17+) | 260 | 16 |
| **PvP 竞技** | PvP 对战 | ZGC + 分代 | 无上限 | 8 |
| **大型整合包** | 250+ 模组 | Shenandoah/G1GC | 260 | 12 |

## GC 选择策略

- **Java 8** — G1GC（唯一选择）
- **Java 17-20** — ZGC（高配/PvP）或 G1GC（一般）
- **Java 21+** — ZGC 分代模式（高配/PvP）或 Shenandoah（大堆内存）

## G1GC 精调参数

ViewNMGame 集成了社区基准测试的最优 G1GC 配置：

```
-XX:MaxGCPauseMillis=37
-XX:InitiatingHeapOccupancyPercent=10
-XX:G1NewSizePercent=23
-XX:G1MaxNewSizePercent=40
-XX:G1MixedGCCountTarget=3
-XX:GCTimeRatio=99
```

## 世界加载优化

- 进程优先级设为 `ABOVE_NORMAL`（避免抢占音频驱动）
- `-Xms = -Xmx`（消除堆扩展停顿）
- `-XX:+AlwaysPreTouch`（预分配内存页）

## options.txt 自动注入

首次启动时自动生成优化的 `options.txt`，根据预设配置：

- `maxFps:260`（解锁 Minecraft 默认 120 帧上限）
- `enableVsync:false`（避免锁刷新率）
- 渲染距离、粒子效果、图形模式按预设配置
