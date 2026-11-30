"$schema" = 'https://starship.rs/config-schema.json'
add_newline = false

# Rendered by tarmilian on every theme change. Edit the template in
# ~/.config/tarmilian/templates/, not the generated ~/.config/starship.toml.

format = """
[╭────────────────────────────────────────────────────Ｏ](bold color_bg1)
[│](bold color_bg1)[░▒▓](color_bg1)\
$os\
$username\
[](bg:color_bg1 fg:color_bg1)\
$directory\
[](fg:color_bg1 bg:color_bg2)\
$git_branch\
$git_status\
[](fg:color_bg2 bg:color_bg3)\
$c\
$cpp\
$rust\
$golang\
$nodejs\
$php\
$java\
$kotlin\
$haskell\
$python\
[](fg:color_bg3 bg:color_bg4)\
$docker_context\
$conda\
$pixi\
[](fg:color_bg4 bg:color_bg5)\
$time\
[ ](fg:color_bg5)\
$line_break$character"""

palette = 'theme'

[palettes.theme]
color_fg0 = '{{ foreground }}'
color_bg0 = '{{ background }}'
color_bg1 = '{{ accent }}'
color_bg2 = '{{ mix accent background 20% }}'
color_bg3 = '{{ mix accent background 40% }}'
color_bg4 = '{{ mix accent background 60% }}'
color_bg5 = '{{ mix accent background 75% }}'
color_blue = '{{ color4 }}'
color_aqua = '{{ color6 }}'
color_green = '{{ color2 }}'
color_orange = '{{ color3 }}'
color_purple = '{{ color12 }}'
color_red = '{{ color9 }}'
color_yellow = '{{ color11 }}'

[os]
disabled = false
style = "bg:color_bg1 fg:color_fg0"

[os.symbols]
Windows = "󰍲"
Ubuntu = "󰕈"
SUSE = ""
Raspbian = "󰐿"
Mint = "󰣭"
Macos = "󰀵"
Manjaro = ""
Linux = "󰌽"
Gentoo = "󰣨"
Fedora = "󰣛"
Alpine = ""
Amazon = ""
Android = ""
Arch = "🜲"
CachyOS = "󰣇"
Artix = "󰣇"
EndeavourOS = ""
CentOS = ""
Debian = "󰣚"
Redhat = "󱄛"
RedHatEnterprise = "󱄛"
Pop = ""

[username]
show_always = true
style_user = "bg:color_bg1 fg:color_fg0"
style_root = "bg:color_red fg:color_fg0"
format = '[ $user ]($style)'

[directory]
style = "fg:color_fg0 bg:color_bg1"
format = "[ $path ]($style)"
truncation_length = 3
truncation_symbol = "…/"

[git_branch]
symbol = ""
style = "bg:color_aqua"
format = '[[ $symbol $branch ](fg:color_bg0 bg:color_aqua)]($style)'

[git_status]
style = "bg:color_aqua"
format = '[[($all_status$ahead_behind )](fg:color_bg0 bg:color_aqua)]($style)'

[nodejs]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[c]
symbol = " "
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[cpp]
symbol = " "
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[rust]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[golang]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[php]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[java]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[kotlin]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[haskell]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[python]
symbol = ""
style = "bg:color_blue"
format = '[[ $symbol( $version) ](fg:color_bg0 bg:color_blue)]($style)'

[docker_context]
symbol = ""
style = "bg:color_bg3"
format = '[[ $symbol( $context) ](fg:color_purple bg:color_bg3)]($style)'

[conda]
style = "bg:color_bg3"
format = '[[ $symbol( $environment) ](fg:color_purple bg:color_bg3)]($style)'

[pixi]
style = "bg:color_bg3"
format = '[[ $symbol( $version)( $environment) ](fg:color_fg0 bg:color_bg3)]($style)'

[time]
disabled = false
time_format = "%R"
style = "bg:color_bg5"
format = '[[  $time ](fg:color_fg0 bg:color_bg5)]($style)'

[line_break]
disabled = false

[character]
disabled = false
success_symbol = '[╰─](bold color_bg1)[❯](bold color_bg1)'
error_symbol = '[╰─](bold color_red)[✘](bold color_red)'
vimcmd_symbol = '[❮](bold color_bg1)'
vimcmd_replace_one_symbol = '[❮](bold color_purple)'
vimcmd_replace_symbol = '[❮](bold color_purple)'
vimcmd_visual_symbol = '[❮](bold color_bg1)'


