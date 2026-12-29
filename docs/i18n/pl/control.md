# Pedały, pady i inne programy

Spektakl można uruchamiać spoza klawiatury komputera. Jest to wyłączone, dopóki nie włączysz tego w **Ustawienia**, w części **Sterowanie z zewnątrz**, i działa także
przy zamkniętym oknie.

## MIDI {#midi}

1. Zaznacz **Słuchaj kontrolerów MIDI**. Podłączone są wymienione poniżej.
2. Naciśnij przycisk obok tego, co chcesz robić, a potem pedał, pad lub klawisz kontrolera. Dopóki czeka, to naciśnięcie nic nie robi w spektaklu.

Każdy przycisk [panelu](panel.md) może mieć własny. Jeden komunikat robi jedną rzecz: jeśli nauczysz go ponownie gdzie indziej, opuści pierwsze miejsce.

Jeśli kontroler zostanie odłączony, mówi o tym powiadomienie. Podłącz go znowu, a zadziała od razu.

## OSC {#osc}

Zaznacz **Słuchaj OSC z innych programów** i wysyłaj na pokazany port UDP:

| Adres | Co robi |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Wycisz i zatrzymaj wszystko |
| `/fauste/panic` | ZATRZYMAJ TERAZ |
| `/fauste/black` | Zostawia czarny [ekran](projection.md). Dźwięk trwa |
| `/fauste/pause`, `/fauste/resume` | Wstrzymuje wszystko i wznawia |
| `/fauste/next`, `/fauste/previous` | Przechodzą o jeden cue dalej lub wstecz |
| `/fauste/standby` z numerem, na przykład `2.1` | Ustawia ten cue jako następny |
| `/fauste/panel/1` | Pierwszy przycisk panelu, i tak dalej |

Pierwszy argument równy 0 to puszczony przycisk i nic nie robi.

Słyszane są tylko programy na tym komputerze. **Także z innych urządzeń w sieci** otwiera to dla wszystkich, bez hasła: użyj sieci, którą kontrolujesz tylko ty.

W drugą stronę cue może [wysyłać komunikaty](messages.md) do innych urządzeń.

## Czego nie mogą {#what-they-cannot-do}

To, co przychodzi z zewnątrz, podlega tym samym zasadom co ty: dwa GO zbyt blisko siebie to jedno, a cue, który nie jest gotowy, nie uruchamia następnego. Nie może zmieniać
spektaklu. Polecenie spóźnione o ponad sekundę jest odrzucane, chyba że coś zatrzymuje.
