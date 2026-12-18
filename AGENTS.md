# HelixTSV

与用户交流及 docs 使用中文，README、源码注释、诊断和提交使用英文。变更行为先补测试，公开接口变化同步 GUIDE 和 CHANGELOG。新增依赖先征得同意。

平台指令仅在内部使用，unsafe 必须说明目标特性、地址范围及对齐条件。扫描器改动须对照 memchr2，覆盖短读取、跨块、尾部和空字段。发布前按 docs/RELEASE_PLAN.md 验证。未经授权不上传注册表。
