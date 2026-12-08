# Lists the recipes.
default:
    @just --list

# Takes a screenshot of every example with iced's simulator, for the README.
#
# Each example boots in `iced_test::Simulator` instead of opening a window,
# plays the steps given in its `main` (like opening a picker), and saves a PNG
# named after it in `dir`. `examples/shared/screenshot.rs` does the work.
screenshots dir="images/showcase":
    #!/usr/bin/env bash
    set -euo pipefail

    mkdir -p "{{ dir }}"

    # example:image name. The images the README shows keep their names.
    for entry in \
        color_palette:color_palette \
        color_picker:color_picker \
        context_menu:context_menu \
        custom_layout:custom_layout \
        date_picker:date_picker \
        drop_down:drop_down \
        drop_down_test:drop_down_test \
        dropdown_pos:dropdown_pos \
        menu:menu \
        menu_test:menu_test \
        number_input:number_input \
        side_bar:sidebar \
        slide_bar:slide_bar \
        spinner:spinner \
        time_picker:time_picker
    do
        example="${entry%%:*}"
        image="$(realpath -m "{{ dir }}/${entry##*:}.png")"

        echo "Taking a screenshot of ${example}"
        ICED_AW_SCREENSHOT="${image}" cargo run --quiet \
            --example "${example}" \
            --features "full iced/smol iced/image"
    done
