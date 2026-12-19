---
title: Studio 与日常输入体验
description: 介绍 Otoha 的上下文消歧、Tab 原地整句切换、离线小工具、全拼/双拼方案以及 Otoha Studio 的常用设置。
---

# Studio 与日常输入体验

Otoha Studio 是按需打开的图形设置面板。在里面改完方案、手感或模型会立刻生效，不用重启输入法；默认关闭窗口就退出释放内存（如果需要常驻系统托盘，可在「手感与隐私」中打开）。

## 1. 上下文消歧与离线小工具

- **跟着前文选词**：起句时输入法会自动读取光标前面刚打过的文字，同一串拼音会随语境切换整句。比如同样输入 `zhe'ge'jie'kou'ting'qi'lai'you'dian'bu'tai'he'li`，聊后端路由时会给出「这个**接口**听起来有点不太合理」，聊延期理由时则会给出「这个**借口**听起来有点不太合理」。
- **临时无痕隐私模式**：在聊天或敏感窗口不想留下学习记录和前文缓存时，可以随时开启无痕隐私模式（ZDR），详见 [隐私边界与诊断采集](/security/privacy-architecture)。
- **自带离线实用工具**：完全不联网即可直接触发几个高频小功能（底层由可扩展规则包提供）：
  - 数学计算：输入 `=sqrt(2)*100`、`=(128+64)*3` 直接出结果；
  - 日期与大写金额：输入 `date`、`time`、`rmb12800` 展开日期和财务规范人民币大写；
  - 成对排版引号：按 `Shift+[` 快捷输出直角引号（`「」` / `『』`）。

## 2. 切换全拼与双拼方案

在 **输入方案** 页点击卡片即可切换全拼、7 套内置双拼（小鹤、自然码、微软、搜狗、紫光、智能 ABC、拼音加加）或自定义双拼键位。

- 全拼支持整句连打、声母简拼与简全混拼（例如 `wshizgr` 切出「我是中国人」），未敲完末音节也能提前给出预测。
- 用双拼打字时，候选框第一行会自动把双拼键码展开为 `'` 分隔的全拼音节，方便核对。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/studio-schemes-light.png" alt="Otoha Studio 输入方案页面（浅色主题）：全拼与小鹤双拼键位图" />
  <img class="otoha-img-dark" src="/assets/screenshots/studio-schemes-dark.png" alt="Otoha Studio 输入方案页面（深色主题）：全拼与小鹤双拼键位图" />
  <figcaption>「输入方案」页：全拼、7 套主流双拼与自定义键位编辑器</figcaption>
</figure>

## 3. 按 `Tab` 原地切换同音整句

打完一整句发现个别字同音选岔了（比如「他 / 她」「实验 / 试验」「做 / 作」），或者连拼出现多种切分（比如 `xian` / `xi'an`）时，不需要退格重打。

默认候选栏把第 1 项留给整句，第 2–7 项留给词组和单字。如果模型发现还有接近的备选整句，停手约半秒后第 1 候选末尾会亮起一个 `⇥` 轻提示：

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/fcitx5-typing-light.png" alt="停手后第 1 候选末尾亮起 ⇥ 提示的 Fluent 2 候选框（浅色主题）" />
  <img class="otoha-img-dark" src="/assets/screenshots/fcitx5-typing-dark.png" alt="停手后第 1 候选末尾亮起 ⇥ 提示的 Fluent 2 候选框（深色主题）" />
  <figcaption>停手防抖后，第 1 候选末尾亮起 ⇥，提示存在读音相同的备选整句</figcaption>
</figure>

这时按 `Tab`（或 `Shift + Tab` 反向切换），第 1 候选会原地切换并在末尾标出差异字，其余候选位置不变；如果切到了不同的音节切分，顶部的拼音行也会同步更新。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/fcitx5-tab-light.png" alt="按下 Tab 后第 1 候选原地切换为试验并显示差异注释（浅色主题）" />
  <img class="otoha-img-dark" src="/assets/screenshots/fcitx5-tab-dark.png" alt="按下 Tab 后第 1 候选原地切换为试验并显示差异注释（深色主题）" />
  <figcaption>按下 Tab 后第 1 候选原地切换为「试验」，仅差异词触发上浮与柔光提示</figcaption>
</figure>

## 4. 调整手感与候选框外观

在 **手感与隐私** 页中，常用项平铺展示：每页候选数（默认 7，可选 3–9）、Fluent 2 流畅候选框开关、主题、字号、减弱动态效果、标点顶屏、简繁输出和整句切换快捷键（`Tab`、反引号 `` ` `` 或关闭）。翻页键、以词定字（`[` / `]`）、提示灵敏度和排除统计应用收在底部的折叠区里。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/studio-preferences-light.png" alt="Otoha Studio 手感与隐私设置页面（浅色主题）" />
  <img class="otoha-img-dark" src="/assets/screenshots/studio-preferences-dark.png" alt="Otoha Studio 手感与隐私设置页面（深色主题）" />
  <figcaption>「手感与隐私」页：高频选项平铺展示，低频微调折叠收纳</figcaption>
</figure>

## 5. 切换模型、SAE 补丁与扩展包

在 **推理引擎** 页可以直接下载官方模型、导入本地模型文件、管理绑定到对应模型的 [SAE 特征补丁](/guide/sae-customization)，或叠加独立词库与规则包。切换模型时个人短语和设置保持不变；如果新模型手感不合胃口，可以一键回滚并锁定版本。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/studio-models-light.png" alt="Otoha Studio 推理引擎页（浅色主题）：官方模型库、SAE 补丁管理与扩展包切换" />
  <img class="otoha-img-dark" src="/assets/screenshots/studio-models-dark.png" alt="Otoha Studio 推理引擎页（深色主题）：官方模型库、SAE 补丁管理与扩展包切换" />
  <figcaption>「推理引擎」页：在线拉取、本地导入、SAE 补丁管理、热切换与回滚</figcaption>
</figure>

习惯终端操作的用户可以直接用 `otohactl` 完成同样的事（完整命令见 [otohactl 命令行参考](/spec/cli-reference)）：

```bash
# 导入并立即切换本地模型包
otohactl model import path/to/model.omp --switch

# 导入并启用扩展词库包或规则包
otohactl lexicon import path/to/domain.olp
otohactl rule import path/to/toolbox.orp

# 查看当前状态并体检
otohactl status
otohactl doctor
```
