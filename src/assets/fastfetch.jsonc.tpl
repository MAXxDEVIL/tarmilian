
{
    "$schema": "https://github.com/fastfetch-cli/fastfetch/raw/dev/doc/json_schema.json",

    // Optional: add your own image, then uncomment this block.
    // "logo": {
    //     "source": "~/.config/tarmilian/logo.png",
    //     "type": "kitty",
    //     "height": 10,
    //     "padding": { "top": 4, "left": 2 }
    // },

    "modules": [
        "break",
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m┌─────────────────────────Hardware──────────────────────────────┐"
        },
        {
            "type": "host",
            "key": " PC",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "cpu",
            "key": "│ ├",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "gpu",
            "key": "│ ├󰍛",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "memory",
            "key": "│ ├󰍛",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m└───────────────────────────────────────────────────────────────┘"
        },

        "break",
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m┌─────────────────────────Software──────────────────────────────┐"
        },
        {
            "type": "os",
            "key": "󰣇 OS",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "kernel",
            "key": "│ ├",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "packages",
            "key": "│ ├󰏖",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "shell",
            "key": "└ └",
            "keyColor": "{{ accent }}"
        },

        "break",
        {
            "type": "de",
            "key": " DE",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "lm",
            "key": "│ ├",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "wm",
            "key": "│ ├",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "wmtheme",
            "key": "└ └󰉼",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m└───────────────────────────────────────────────────────────────┘"
        },

        "break",
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m┌─────────────────────────Uptime / Age──────────────────────────┐"
        },
        {
            "type": "command",
            "key": "  OS Age ",
            "keyColor": "{{ accent }}",
            "text": "birth_install=$(stat -c %W /); current=$(date +%s); time_progression=$((current - birth_install)); days_difference=$((time_progression / 86400)); echo $days_difference days"
        },
        {
            "type": "uptime",
            "key": "  Uptime ",
            "keyColor": "{{ accent }}"
        },
        {
            "type": "custom",
            "format": "\u001b[38;2;{{ accent_rgb }}m└───────────────────────────────────────────────────────────────┘"
        }
    ]
}




