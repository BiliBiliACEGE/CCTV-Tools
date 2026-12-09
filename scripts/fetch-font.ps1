# 重新生成内嵌中文字体子集
#
# egui 自带字体不含 CJK，界面会显示方块，因此项目内嵌 Noto Sans SC 的子集。
# 仓库只提交 assets/fonts/NotoSansSC-Subset.ttf；本脚本用于在字体更新时重新生成。
#
# 依赖：python 3 + fonttools（pip install fonttools）

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$fonts = Join-Path $root 'assets\fonts'
New-Item -ItemType Directory -Force -Path $fonts | Out-Null

# Google Fonts 的旧 UA 会返回 truetype 而不是 woff2
$ua = 'Mozilla/5.0 (X11; Linux i686) AppleWebKit/534.30 (KHTML, like Gecko) Ubuntu/11.04 Chromium/12.0.742.112'
$css = Invoke-WebRequest 'https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@400' -Headers @{ 'User-Agent' = $ua } -TimeoutSec 60 -UseBasicParsing
$url = ([regex]::Matches($css.Content, 'https://[^)\s]+\.ttf') | Select-Object -First 1).Value
if (-not $url) { throw '未能从 Google Fonts 拿到 ttf 地址' }

$raw = Join-Path $fonts 'NotoSansSC-Regular.ttf'
Write-Host "下载 $url"
Invoke-WebRequest $url -OutFile $raw -TimeoutSec 300 -UseBasicParsing

# 拉丁 + 标点 + 常用符号 + CJK 统一汉字 + 兼容汉字 + 全角
$unicodes = 'U+0020-007E,U+00A0-00FF,U+2010-2027,U+2030,U+20AC,U+2190-21FF,U+2200-22FF,' +
            'U+2460-24FF,U+25A0-25FF,U+2600-26FF,U+2700-27BF,U+3000-303F,U+4E00-9FFF,' +
            'U+F900-FAFF,U+FE30-FE4F,U+FF00-FFEF'

python -m fontTools.subset $raw --unicodes="$unicodes" --no-hinting --desubroutinize `
    --drop-tables+=DSIG --output-file=(Join-Path $fonts 'NotoSansSC-Subset.ttf')

$size = (Get-Item (Join-Path $fonts 'NotoSansSC-Subset.ttf')).Length
Write-Host "已生成 NotoSansSC-Subset.ttf：$([math]::Round($size / 1MB, 2)) MB"
Write-Host '原始全量字体已被 .gitignore 忽略，可删除。'
