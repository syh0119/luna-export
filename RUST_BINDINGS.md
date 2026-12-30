# 可选 Rust 绑定

入口为 bindings/TagsBindings.java 与 bindings/MetadataBindings.java，分别读取 JVM 属性 luna.tags.mode 和 luna.metadata.mode。使用宿主的 Tags。offline/Metadata.java 只作为回放参考。两个单元的通用 JNI 类只需编译一套。

宿主入口保持不变。默认 old 使用原实现。shadow 同时计算并返回原结果，new 优先使用 Rust。库缺失时回退到原实现。撤销开关并重启即可恢复默认行为。

JDK 17 下只将单元内 java/rustanything 的桥接类加入宿主。java/com 为回放代理，请单独编译。通过 java.library.path 指向相应的 target/release 目录。桌面加载已验证，Android 尚未进行真机测试。

## 构建和单测

已验证 Rust 1.99.0 与 rust-anything 6.3.0。

~~~sh
cargo test --locked --manifest-path rust/luna-tags/Cargo.toml
rust-anything build rust/luna-tags
cargo test --locked --manifest-path offline/rust/luna-metadata/Cargo.toml
rust-anything build offline/rust/luna-metadata
~~~

## 本地验收

| 单元 | 导出 | 精确回放 | gate | 含桥接倍率 |
|---|---:|---:|---|---:|
| luna-tags | 5 | 1217/1217 | 通过 | 0.412× |
| luna-metadata | 3 | 829/829 | 通过 | 0.230× |

倍率是桌面微基准中原实现耗时除以含桥接的 Rust 耗时。小于 1 表示该组更慢。应用端到端性能未测。原始录制与编译产物保存在本地交付包。
