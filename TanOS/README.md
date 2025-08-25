# TanOS - A Rust-based Linux-like Operating System

## 项目概述

TanOS 是一个使用 Rust 语言开发的类 Linux 操作系统内核，遵循 Linux 的设计哲学和架构模式。该项目旨在展示如何使用现代内存安全语言构建一个功能完整的操作系统内核。

## 已完成功能模块

### 1. 核心架构 (Core Architecture)
- **引导启动**: 支持 Multiboot 标准引导
- **内存管理**: 物理内存管理和虚拟内存分页
- **中断处理**: IDT (中断描述符表) 和 PIC (可编程中断控制器)
- **全局描述符表**: GDT 用于内存分段保护

### 2. 进程管理 (Process Management) - `src/process/`
- **进程控制块 (PCB)**: 管理进程状态和上下文
- **进程状态机**: Running, Ready, Blocked, Zombie 状态
- **调度器**: 简单的轮询调度算法
- **上下文切换**: 支持寄存器保存和恢复

### 3. 文件系统 (Filesystem) - `src/fs/`
- **Inode 结构**: 类 Unix 的文件索引节点
- **目录管理**: 支持文件和目录的创建、列举
- **权限系统**: 基于 uid/gid 的访问控制
- **文件操作**: 基本的文件读写功能

### 4. 网络协议栈 (Network Stack) - `src/net/`
- **协议支持**: TCP, UDP, ICMP 协议处理
- **套接字管理**: 完整的 socket API 实现
- **连接状态**: 支持完整的 TCP 状态机
- **数据包处理**: 接收和发送队列管理

### 5. 系统接口 (System Interfaces)
- **系统调用**: 基本的 syscall 处理框架
- **VGA 输出**: 文本模式下的控制台输出
- **键盘输入**: PS/2 键盘驱动支持
- **内存分配**: 堆内存分配器实现

## 项目结构

```
src/
├── main.rs          # 内核入口点
├── allocator.rs     # 内存分配器
├── gdt.rs          # 全局描述符表
├── interrupts.rs   # 中断处理
├── memory.rs       # 内存管理
├── vga_buffer.rs   # 显示输出
├── syscall.rs      # 系统调用
├── process/        # 进程管理
│   └── mod.rs
├── fs/             # 文件系统
│   └── mod.rs
└── net/            # 网络协议栈
    └── mod.rs
```

## 构建和运行

### 环境要求
- Rust 工具链 (nightly)
- QEMU 虚拟机
- `bootimage` 工具包

### 构建命令
```bash
# 安装目标平台支持
rustup target add x86_64-unknown-none

# 安装 bootimage
cargo install bootimage

# 编译内核
cargo build

# 生成可引导镜像
cargo bootimage
```

### 运行命令
```bash
# 使用 QEMU 运行
qemu-system-x86_64 -drive format=raw,file=target/x86_64-tanos/debug/bootimage-tanos.bin

# 带调试信息的运行
qemu-system-x86_64 -drive format=raw,file=target/x86_64-tanos/debug/bootimage-tanos.bin -serial stdio -no-reboot
```

## 后续扩展计划

### 短期目标 (v0.2)
1. **完善内存管理**
   - 实现 buddy 分配器
   - 添加虚拟内存交换支持
   - 完善页错误处理

2. **增强进程管理**
   - 实现 fork() 和 exec() 系统调用
   - 添加信号处理机制
   - 实现进程间通信 (IPC)

3. **扩展文件系统**
   - 支持 ext2 文件系统格式
   - 添加块设备驱动
   - 实现文件缓存机制

### 中期目标 (v0.5)
1. **网络协议完善**
   - 实现完整的 TCP/IP 协议栈
   - 添加网络设备驱动
   - 支持基本的网络服务

2. **用户空间支持**
   - 实现 ELF 加载器
   - 添加基本的 C 库支持
   - 支持用户态程序运行

3. **设备驱动框架**
   - 统一的设备驱动模型
   - PCI 设备枚举和支持
   - 即插即用设备支持

### 长期目标 (v1.0)
1. **多处理器支持**
   - SMP 对称多处理
   - 处理器间中断
   - 负载均衡调度

2. **安全特性**
   - 用户权限分离
   - 内存保护机制
   - 安全启动支持

3. **标准兼容**
   - POSIX 系统调用兼容
   - 常见硬件驱动支持
   - 应用程序生态建设

## 打包成完整 OS 系统

### 1. 创建根文件系统
```bash
# 创建基本的目录结构
mkdir -p rootfs/{bin,dev,etc,home,lib,proc,root,sbin,tmp,usr,var}

# 添加初始化脚本
echo '#!/bin/sh' > rootfs/init
echo 'mount -t proc proc /proc' >> rootfs/init
echo 'exec /bin/sh' >> rootfs/init
chmod +x rootfs/init

# 添加基本工具程序
```

### 2. 构建系统镜像
```bash
# 创建磁盘镜像
dd if=/dev/zero of=tanos.img bs=1M count=64
mkfs.ext2 tanos.img

# 挂载并复制文件系统
sudo mount tanos.img /mnt
sudo cp -r rootfs/* /mnt
sudo umount /mnt
```

### 3. 集成引导加载器
```bash
# 使用 GRUB 作为引导器
grub-mkrescue -o tanos.iso tanos.img

# 或者使用自定义引导程序
cargo build --release
objcopy -O binary target/x86_64-tanos/release/tanos tanos.bin
```

### 4. 创建发布包
```bash
# 创建完整的发行版镜像
tar czvf tanos-0.1.0.tar.gz \
    tanos.bin \
    tanos.img \
    README.md \
    LICENSE \
    scripts/
```

### 5. 自动化构建脚本
创建 `build.sh` 自动化整个构建过程：
- 内核编译
- 根文件系统构建
- 磁盘镜像制作
- 引导器集成
- 测试运行

## 开发指南

### 代码风格
- 遵循 Rust 官方编码规范
- 使用 `clippy` 进行代码检查
- 所有 unsafe 代码必须详细注释

### 测试策略
- 单元测试: 针对每个模块的功能测试
- 集成测试: 模块间交互测试
- 系统测试: 完整系统功能验证

### 贡献指南
1. Fork 项目仓库
2. 创建功能分支
3. 提交代码变更
4. 创建 Pull Request
5. 通过 CI 测试后合并

## 许可证

本项目采用 MIT 许可证开源，允许自由使用、修改和分发。

## 联系方式

- 项目主页: https://github.com/Traceless-YS/TanOS.git
- 项目主页：https://gitee.com/Traceless-YS/tan-os.git
- 问题追踪: GitHub Issues
- 讨论区: GitHub Discussions

---

*TanOS - Building a safer operating system with Rust*