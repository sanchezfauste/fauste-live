# Światła i inne urządzenia

Cue może wysłać komunikat do innego urządzenia: konsolety świateł, konsolety dźwięku lub innego
programu. Jedno GO przynosi wtedy dźwięk, obraz i światło.

Fauste Live nie steruje światłami. Mówi twojej konsolecie, co ma zrobić, na przykład przejść do
jej następnego cue, a konsoleta musi być przygotowana, by usłyszeć to przez **MIDI** lub
**OSC**. Jej instrukcja mówi, jakie komunikaty przyjmuje.

## Powiedz, dokąd idą {#say-where-they-go}

W **Ustawienia**, w części **Komunikaty do innych urządzeń**:

- **Dodaj cel OSC**, dla urządzenia w sieci: wpisz jego adres IP, na przykład `192.168.1.20`, i
  port, na którym słucha.
- **Dodaj cel MIDI**, dla urządzenia podłączonego do tego komputera, i wybierz jego wyjście.

Nadaj każdemu nazwę, na przykład *Światła*. Spektakl przechowuje tylko nazwę, więc na innym
komputerze raz mówisz, gdzie są *Światła*, i wszystkie cue są w porządku.

![Cel w ustawieniach](../../images/guide/destinations.png)

## Dodaj komunikat {#add-a-message}

Naciśnij **Dodaj**, **Komunikat do innego urządzenia**. W jego szczegółach wybierz:

- **Co jest wysyłane.** Przez OSC: adres, na przykład `/cue/1/start`, i argumenty, jeśli są
  potrzebne. Przez MIDI: nuta, zmiana kontrolera, zmiana programu albo cały komunikat
  szesnastkowo, bo tak zapisuje się sterowanie spektaklem.
- **Cel:** jeden z twoich.

![Szczegóły cue z komunikatem](../../images/guide/message.png)

**Wyślij teraz** wypróbowuje go bez ruszania listy. Jest tylko w trybie Próba.

To cue jak każdy inny: może czekać, być w [grupie](cues.md#cues-that-fire-cues) z dźwiękiem,
następować po innym cue, być w [panelu](panel.md) albo mieć godzinę. Aby uruchomić światło
razem z muzyką, ustaw **Kontynuuj** w pierwszym z nich.

## Gdy nie jest wysyłany {#when-it-is-not-sent}

Dźwięk nigdy nie czeka na komunikat, a GO zawsze działa dalej. Jeśli któregoś nie da się
wysłać, powiadomienie mówi, którego i dlaczego, a [raport](show.md#the-report) też. Ten, który
nie mógł wyjść w ciągu sekundy, nie jest wysyłany z opóźnieniem.

**Sprawdź** mówi, które komunikaty są źle zapisane, nie mają celu na tym komputerze albo idą do
wyjścia MIDI, które nie jest podłączone.

Nie może natomiast wiedzieć, czy drugie urządzenie go usłyszało. OSC nie daje odpowiedzi, więc
wypróbuj każdy komunikat na próbie, z prawdziwą konsoletą.

## Co niczego nie wysyła {#what-does-not-send}

**ZATRZYMAJ TERAZ** i **Wycisz i zatrzymaj wszystko** niczego nie wysyłają: światło zostaje
takie, jakie jest. Jeśli potrzebujesz czegoś innego, przygotuj do tego cue w panelu.

Na [Androidzie](phone.md) komunikaty nie są wysyłane. **Sprawdź** o tym mówi.
