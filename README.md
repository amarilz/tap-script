# tap-script

Dictate into the active application using your microphone and [TinyASR](https://github.com/dkaraush/tinyasr). Speech recognition runs locally.

## Install

Build and install the command with Rust and Cargo.

```sh
cargo install --locked --path .
```

On Linux, use an X11 session with ALSA and libxdo. On Debian and Ubuntu, install `libasound2-dev` and `libxdo-dev` before building.

## Dictate

```sh
tap-script toggle
```

Run the command once to start recording from the default microphone. Leave that process running and invoke the command again from a shortcut or another terminal to stop. Keep the destination text field focused. The first process transcribes the recording, replaces the clipboard contents with the text and sends Cmd+V on macOS or Ctrl+V on Linux and Windows.

English is the default. Choose a [language code](https://github.com/dkaraush/tinyasr/blob/main/models.json) when starting the recording. For Italian, use

```sh
tap-script toggle --language it
```

The first transcription downloads the required models from Hugging Face. Subsequent recordings can reuse the cached models offline. On macOS, the cache is in `~/Library/Caches/tap-script`. Audio stays in memory.

## macOS recording indicator

A floating panel near the bottom of the screen shows elapsed time and microphone volume while recording. It displays download and transcription progress, then briefly reports the outcome. The panel leaves keyboard focus with the active application.

## Hammerspoon

Add this binding to `~/.hammerspoon/init.lua` and reload the configuration. Press **Cmd + '** once to start dictating in Italian and again to stop. Grant microphone and Accessibility permissions when prompted.

```lua
local tapPath = os.getenv("HOME") .. "/.cargo/bin/tap-script"
hs.hotkey.bind({"cmd"}, "'", function()
    hs.task.new(tapPath, function(code, _, err)
        if code ~= 0 then hs.alert.show(err) end
    end, {"toggle", "--language", "it"}):start()
end)
```

## License

tap-script is licensed under the [MIT License](LICENSE).
TinyASR is licensed under [Apache 2.0](TinyASR-LICENSE.txt).
