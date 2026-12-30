---
area: docs
type: preference
status: active
summary: README 只写给人看,要专业、美观、简洁;给 agent 用的内部规则放项目记忆
created: 2026-12-30
verified: 2026-12-30
anchors:
  - README.md
---
用户指出 README 里有很多给 AI 看的内容,要求移到项目记忆,README 重写得专业、美观、简洁。
**Why**:README 面向使用者,分支规则、合成流程、冲突处理这类内部约定会淹没他们要找的内容。
**How to apply**:README 只留介绍、特性、快速开始、示例、目录、与上游的关系和许可证;维护流程和决策理由写进 `.agents/memory`。不放 hello 示例的截图,用户认为多余。
