<div align="center">

<img src="../icons/128.png" width="72" alt="Icona di Sweet Spot">

# Sweet Spot per il computer

[English](desktop.md) · **Italiano** · [← README](../README.it.md)

</div>

Lo stesso motore audio dell'estensione, per tutto ciò che il computer suona: lettori, giochi, chiamate, browser. Scegli tu quali programmi ci passano.

<p align="center"><img src="desktop-main.it.png" width="420" alt="La finestra dell'app con indicatori, profilo, preset e periferica"> <img src="desktop-programs.it.png" width="420" alt="La scheda Programmi: ogni programma segue la regola generale, oppure è sempre attivo o sempre spento"></p>

> [!NOTE]
> È una prima versione, provata con periferiche simulate. Guarda [cosa è stato provato](#cosa-è-stato-provato).

## App o estensione?

| | App | Estensione |
|---|---|---|
| Agisce su | Ogni programma | I siti, una scheda alla volta |
| Scegli | Programmi | Siti e schede |
| Canali | Fino a 12 (7.1.4) su Linux e macOS, quanti ne offre la periferica su Windows | Fino a 12 in Chromium, 8 in Firefox |
| 5.1 vero dai siti di streaming | Solo se il browser lo manda | Sì, dove il sito lo permette |
| Serve | Un'installazione | Solo il browser |

Puoi tenerle entrambe. **Nella scheda Programmi dell'app metti il browser su Sempre spento se lì lavora l'estensione**, altrimenti il suo audio viene elaborato due volte.

## Installazione

Scarica il pacchetto per il tuo sistema dalla [pagina delle release](https://github.com/KonjikiNoYami1991/SweetSpot/releases).

### Linux

Serve PipeWire 0.3.65 o successivo con WirePlumber, lo standard delle distribuzioni desktop attuali. I sistemi che usano ancora PulseAudio non sono supportati.

| Pacchetto | Per |
|---|---|
| `.deb` | Debian 12, Ubuntu 24.04 e successive, Mint 22 |
| `.rpm` | Fedora, openSUSE |
| `.AppImage` | Tutte le altre. Rendilo eseguibile e aprilo |

Premi **Attiva**. Compare una periferica chiamata *Sweet Spot*, che diventa l'uscita del sistema. Quando spegni o chiudi l'app torna l'uscita di prima.

### Windows

Serve Windows 10 versione 2004 o successiva. Non servono driver né cavi virtuali.

1. Apri il programma di installazione. **Non è firmato**, quindi Windows mostra *PC protetto da Windows*: scegli **Ulteriori informazioni**, poi **Esegui comunque**.
2. Scegli se installarla **per chiunque usi questo computer** o **solo per te**. Con un account amministratore Windows chiede prima il permesso; senza, l'app si installa solo per te. In ogni caso ciascun utente ha le sue impostazioni. Se era già installata nell'altro modo, il programma di installazione la sposta: resta una copia sola, con le tue impostazioni.
3. Per il surround apri `mmsys.cpl`, seleziona le tue casse, premi **Configura** e scegli 5.1 o 7.1. I programmi mandano solo i canali impostati lì.
4. Premi **Attiva**.

Per gli script: `/S` installa in silenzio, con `/AllUsers` o `/CurrentUser` per scegliere. Prima di rimuovere un'app installata per tutti, chiudila anche nelle sessioni degli altri utenti.

Con l'app attiva ogni programma suona 80 dB più piano, troppo piano per sentirlo, e l'app ne riproduce l'audio a livello pieno. Quando la spegni, la chiudi o si interrompe all'improvviso, i programmi riprendono il loro volume. Se spegni il computer con l'app attiva, all'accesso successivo Windows la avvia una volta per fare lo stesso. Se un programma dovesse restare muto, apri Sweet Spot.

**Film in 5.1 con cuffie stereo.** I programmi vedono una periferica stereo e mandano stereo. Per avere tutti i canali devono suonare su un'uscita surround: una vera che non usi, per esempio una HDMI libera, o un cavo virtuale come [VB-CABLE](https://vb-audio.com/Cable/). Impostala su 5.1 o 7.1 in `mmsys.cpl` e sceglila in **Preleva da**. È facoltativo.

### macOS

Serve macOS 14.2 o successivo. Non servono driver.

1. Apri il `.dmg` e trascina Sweet Spot in Applicazioni.
2. **L'app non è autenticata da Apple**, quindi la prima volta macOS la blocca. Apri **Impostazioni di Sistema > Privacy e sicurezza** e premi **Apri comunque**.
3. Premi **Attiva** e consenti la registrazione dell'audio di sistema. Sweet Spot usa il suono solo per elaborarlo e riprodurlo: non salva e non invia nulla.

Se hai rifiutato per errore, consentilo in **Impostazioni di Sistema > Privacy e sicurezza > Registrazione schermo e audio di sistema**.

Con un'uscita stereo i programmi mandano già stereo. Per ricevere 5.1 o 7.1 veri installa [BlackHole](https://github.com/ExistentialAudio/BlackHole), rendilo l'uscita del sistema e scegli cuffie o casse in **Riproduci su**.

## Come si usa

Il pannello è quello dell'estensione, quindi vale la [guida a tutti i comandi](guide.it.md). Queste parti sono diverse.

| Comando | Cosa fa |
|---|---|
| **Riproduci su** | La periferica che suona il risultato. *Come il sistema* segue quella che avevi |
| **Preleva da** (Windows, macOS) | L'uscita su cui suonano i programmi. *Automatico* va bene quasi sempre: su Windows preleva ogni programma da solo |
| **Avvia con il computer** | Apre l'app nascosta, con l'audio come l'avevi lasciato |
| **Programmi > Altri programmi** | Cosa succede ai programmi senza una scelta propria |
| **Programmi > l'elenco** | *Sempre attivo* o *Sempre spento* per un programma. Ha effetto mentre suona |

- **Per elaborare un solo programma** metti *Altri programmi* su Sempre spento e quel programma su *Sempre attivo*.
- **Se su Windows hai scelto un'uscita in Preleva da,** alcuni programmi seguono la tua scelta solo quando ripartono.
- **Ogni periferica ricorda il suo profilo.** Colleghi le cuffie e torna il loro.
- **Chiudere la finestra** lascia l'audio attivo. Per fermarlo usa **Esci** nell'icona vicino all'orologio. Se il tuo desktop Linux non mostra quelle icone, riapri l'app per riavere la finestra.
- **`Alt+Shift+B`** confronta con l'originale da qualsiasi programma, su Windows e macOS.

## Limiti noti

- **Ritardo.** Il suono che passa dall'app arriva un po' più tardi. Il pannello mostra di quanto, dal vivo, sotto il tipo di suono (*Ritardo NN ms*): è una stima, precisa entro circa 10 ms. Su Windows, su un computer di prova, l'app aggiunge circa 50 ms, di cui circa 11 per l'upmix con campo sonoro o il downmix adattivo; la versione 0.1.0 ne aggiungeva da 98 a 131 sullo stesso computer. Le uscite che lavorano solo a passi di 10 ms ne chiedono un po' di più. La maggior parte è Windows che consegna e riprende il suono, e non si può togliere. **Un programma escluso non ha nessun ritardo aggiunto**: fallo per giochi e chiamate. Per film e concerti i lettori possono anticipare il suono per compensare: in mpv è [`audio-delay`](https://github.com/mpv-player/mpv/blob/master/DOCS/man/options.rst) con un valore negativo in secondi, per esempio `audio-delay=-0.05` per 50 ms. Nell'app desktop di Jellyfin la stessa riga va in [*Manual MPV Configuration*](https://github.com/jellyfin/jellyfin-desktop/blob/master/resources/settings/settings_description.json) (letto nel suo codice, non provato).
- **I flussi Dolby Atmos e DTS:X** non vengono decodificati. I lettori devono mandare canali normali (PCM), quindi spegni il passthrough.
- **I servizi protetti** come Netflix potrebbero restare muti su Windows e macOS. Non ancora provato: se succede, escludi il programma.
- **La modalità esclusiva e il passthrough** su Windows saltano l'app, e quel suono non si può elaborare: il lettore ha la periferica tutta per sé. Il passthrough lo fa da solo, anche se nel lettore la modalità esclusiva è spenta. Sweet Spot lo dice, aspetta e riparte da solo quando la periferica si libera.

  Alla voce **Passthrough** dell'app scegli cosa succede. Lasciarlo passare è quanto detto sopra. Provare a elaborarlo fa sì che Windows rifiuti la modalità esclusiva su quell'uscita finché Sweet Spot è acceso, così i lettori ripiegano sui canali normali, se ne sono capaci: mpv e Jellyfin sono fatti per farlo, altri possono dare errore o restare muti. L'impostazione di Windows torna com'era quando cambi idea o chiudi l'app.

  Il modo sicuro è spegnerli entrambi nel lettore e fargli mandare tutti i canali. Nell'[app desktop di Jellyfin](https://github.com/jellyfin/jellyfin-desktop/blob/master/resources/settings/settings_description.json), per esempio: tutti i *Passthrough* ed *Exclusive* spenti, *Device Type* su *Basic*, *Channels* su *5.1* o *7.1*. Per vietarla a tutti i programmi apri `mmsys.cpl`, poi **Proprietà > Avanzate** delle tue casse, e togli la spunta a **Consenti alle applicazioni di assumere il controllo esclusivo del dispositivo**.
- **Su Windows il primo istante di un programma** non viene elaborato: l'app interviene quando sente qualcosa, e poi resta.
- **Un programma che ne avvia altri** (per esempio un launcher di giochi) su Windows viene elaborato insieme a loro. Se escludi uno di quelli, resta escluso anche il launcher.
- **Registrazioni su Windows.** I programmi che registrano soltanto l'audio del computer non vengono toccati. Chi registra *un altro programma* lo sente 80 dB più piano mentre Sweet Spot è attivo.
- **Preleva da su Windows** usa funzioni che Microsoft non documenta, come altri programmi audio. Un aggiornamento di Windows potrebbe romperle.

## Cosa è stato provato

| | Stato |
|---|---|
| Motore audio | Confrontato con quello dell'estensione su 160 impostazioni a caso: stessi campioni |
| Linux, PipeWire con periferiche simulate da stereo a 5.1.4: includere ed escludere programmi, cambiare periferica, spegnere | Provato, a ogni modifica |
| Windows senza cavo: livelli, 5.1, mixer volume, scelta dei programmi, volumi ripristinati dopo un blocco o uno spegnimento, attesa mentre un programma tiene la periferica in modalità esclusiva, rifiutarla su richiesta, ritardo aggiunto | Provato sulle macchine di GitHub con periferiche simulate, a ogni modifica |
| PC Windows con una soundbar vera, 5.1: prova canali, stereo da YouTube a 5.1, file 5.1 veri in foobar2000 e un film con audio AC3 5.1 nell'app desktop di Jellyfin (passthrough spento), riconosciuti subito | Funziona secondo un utente |
| Programma di installazione Windows: per un utente, per tutti, dall'uno all'altro, aggiornamento, rimozione | Provato sulle macchine di GitHub, a ogni modifica |
| Windows con *Preleva da* | Come sopra |
| macOS 26, con una periferica virtuale: livelli, scelta dei programmi | Provato sulle macchine di GitHub. Non ancora su un Mac vero |
| Pacchetti per Windows, macOS e Linux (AppImage) | Installati e aperti |
| Sorgenti con più di due canali su macOS | Non ancora provate |
| Cuffie vere, e periferiche vere su Linux e macOS | Non ancora provate |

## Compilarla

Servono Rust e Node.js. Su Linux anche `libpipewire-0.3-dev`, `clang` e `libwebkit2gtk-4.1-dev`.

```sh
cd desktop
cargo test --release                      # il motore, confrontato campione per campione con l'estensione
python3 test/linux.py                     # tutto il percorso su periferiche finte (dopo cargo build --release --examples)
cd app && mkdir -p web && npx @tauri-apps/cli@2 build
```

| Percorso | Cosa fa |
|---|---|
| `desktop/core` | Il motore audio |
| `desktop/sys` | PipeWire, Core Audio e WASAPI |
| `desktop/app` | Finestra, icona, pacchetti. Il pannello viene da `ui/` |
