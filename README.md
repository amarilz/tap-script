# tap-script

Installa il comando con `cargo install --locked --path .` e lancia

```sh
tap-script toggle --language it
```

La prima esecuzione registra il microfono predefinito. Lascia aperto il processo e ripeti il comando da un altro terminale o con una scorciatoia. La seconda esecuzione ferma la registrazione. Il primo processo trascrive in locale con TinyASR, sostituisce il testo negli appunti e invia Cmd+V su macOS o Ctrl+V su Linux e Windows. Tieni il cursore nel campo di destinazione fino all'incolla.

La lingua scelta all'avvio vale per tutta la registrazione. Il valore predefinito è `en`. Puoi usare ad esempio `it`, `fr` o `de` tra i codici di [TinyASR](https://github.com/dkaraush/tinyasr/blob/main/models.json). Alla prima trascrizione il programma scarica i modelli da Hugging Face nella cache utente (`~/Library/Caches/tap-script` su macOS) e li riutilizza nelle registrazioni successive. L'audio resta in memoria.

## Hammerspoon

Aggiungi questo blocco a `~/.hammerspoon/init.lua` e ricarica la configurazione. L'esempio usa Cmd+Shift+D. Concedi i permessi Microfono e Accessibilità al processo che esegue il comando quando richiesto.

```lua
local tapPath = os.getenv("HOME") .. "/.cargo/bin/tap-script"
hs.hotkey.bind({"cmd", "shift"}, "D", function()
    hs.task.new(tapPath, function(code, _, err)
        if code ~= 0 then hs.alert.show(err) end
    end, {"toggle", "--language", "it"}):start()
end)
```

Su Linux usa una sessione X11 con ALSA e libxdo. Su Debian e Ubuntu installa `libasound2-dev` e `libxdo-dev` per compilare.
