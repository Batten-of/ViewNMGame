# 智能推荐系统

安装光影、资源包或模组后，ViewNMGame 会自动推荐配套优化模组。

## 工作原理

### 1. 系统硬件检测

启动时自动采集：
- GPU 型号与档位（低/中/高）
- 系统内存总量
- CPU 核心数

### 2. 规则引擎

内置 5 类触发规则：

| 规则 | 触发条件 | 推荐内容 |
|------|---------|---------|
| 光影规则 | 安装光影 | Iris/Oculus + Sodium/Embeddium |
| 低端 GPU | GPU 为低端 | Sodium + Lithium + ImmediatelyFast |
| 低内存 | < 8GB 内存 | FerriteCore + Lithium + ModernFix |
| 通用优化 | 任何类型 | Sodium + EntityCulling + ModernFix |
| 资源包规则 | 安装资源包 | Continuity + ETF + CIT-Resewn |

### 3. 依赖查询

通过 Modrinth API 查询已安装项目的声明依赖，自动标记"必须"标签。

## 使用方式

1. 安装任意光影/资源包/模组
2. 页面中出现推荐横幅
3. 点击"安装"一键安装推荐模组
4. 点击 ✕ 关闭，同 ID 不再弹出
