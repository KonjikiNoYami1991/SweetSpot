<div align="center">

<p><img src="../icons/128.png" width="72" alt="Icona di Sweet Spot"></p>

# Guida a Sweet Spot

Ogni sezione del pannello e ogni comando che contiene.

[English](guide.md) · **Italiano** · [← README](../README.it.md)

</div>

Questa guida descrive la versione 0.6.3 dell'app e dell'estensione. La tua la leggi nel pannello, sotto il nome. Nomi, intervalli e valori iniziali sono quelli che vedi nel pannello. A seconda del browser, i decimali possono apparire con il punto o con la virgola. Il **?** accanto a un nome dà in breve quello che leggi qui. La v0.6.0 non ha né quelli né **Ritardo audio**, e dove qui leggi *circa 11 ms* ne impiega 43.

> [!TIP]
> Hai fretta? Vai alla [configurazione per le tue casse](#configurazioni-passo-per-passo), alle [ricette](#ricette) o a [risolvi un problema](#risolvi-un-problema). Il resto può aspettare.

L'[app per computer](desktop.it.md) ha lo stesso pannello. Lì cambia questo:

| Nell'estensione | Nell'app |
|---|---|
| Scheda [Automatico](#automatico), con siti e schede | Scheda **Programmi**, con i [programmi](desktop.it.md#come-si-usa) |
| **Accesso all'audio** | **Riproduci su**, **Preleva da**, **Passthrough** e **Avvia con il computer**, [spiegati qui](desktop.it.md#come-si-usa) |
| Un preset per ogni sito | Il suono è lo stesso per tutti i programmi |

## Indice

**Primi passi:** [Da dove cominciare](#da-dove-cominciare) · [Il percorso del suono](#il-percorso-del-suono) · [Il pannello in breve](#il-pannello-in-breve) · [Configurazioni, passo per passo](#configurazioni-passo-per-passo)<br>
**Scegliere:** [Periferica di uscita](#periferica-di-uscita) · [Preset](#preset) · [Automatico](#automatico)<br>
**Il suono:** [Principale](#principale) · [Volume costante](#volume-costante) · [Upmix](#upmix) · [Campo sonoro](#campo-sonoro) · [Downmix](#downmix) · [Subwoofer](#subwoofer) · [Matrix](#matrix)<br>
**Controllare e confrontare:** [Confronto A/B](#confronto-ab) · [Finestra VU meter](#finestra-vu-meter) · [Prova canali](#prova-canali) · [Calibrazione casse](#calibrazione-casse)<br>
**Consultare:** [Riga in basso](#riga-in-basso) · [Messaggi](#messaggi) · [Risolvi un problema](#risolvi-un-problema) · [Ricette](#ricette) · [Glossario](#glossario)

## Da dove cominciare

1. Fai partire un video o un brano, apri il pannello e premi **Attiva**.
2. Scegli la **Periferica di uscita**.
3. Guarda **Sorgente** e **Uscita**: ti dicono quali schede contano.

| Sorgente e uscita | Cosa succede | Schede che contano |
|---|---|---|
| Meno canali dell'uscita: mono, stereo, 3.0, 4.0, anche 5.1 su un'uscita 7.1 o 7.1.4, o nelle cuffie con 7.1.4 virtuale | Upmix | Upmix, Campo sonoro, Subwoofer |
| Più canali dell'uscita | Downmix | Downmix, e Subwoofer se l'uscita ne ha uno |
| Stessi canali da entrambe le parti | I canali non vengono rimescolati | Principale, Subwoofer |
| Qualsiasi, con **Matrix Mixer** scelto | La tua griglia | Matrix |

**Come leggere i numeri.** Quasi tutti i livelli sono moltiplicatori, non decibel:

| Valore | 0 | 0,25 | 0,5 | 0,71 | 1 | 1,41 | 2 |
|---|---|---|---|---|---|---|---|
| Livello | muto | -12 dB | -6 dB | -3 dB | invariato | +3 dB | +6 dB |

Le modifiche si sentono subito e si salvano da sole.

- **Fai doppio clic su un cursore** per riportarlo al valore iniziale. Svuotare il numero accanto fa lo stesso.
- **Scrivi un numero** per un valore preciso. Se è fuori dall'intervallo, torna al limite più vicino.
- **Da tastiera,** le frecce sinistra e destra passano da una scheda all'altra, e da un valore all'altro di un cursore.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Il percorso del suono

<p><img src="img/chain.it.svg" alt="Dieci passi: sorgente, mix, ampiezza stereo, subwoofer, ritardo posteriori, volume costante, volume, stanza virtuale, calibrazione, limiter"></p>

Conoscere l'ordine risponde a molte domande:

- **Ogni passo lavora su ciò che riceve dal precedente.** Per questo **Volume** non annulla **Volume costante**, e il **Limiter** ha l'ultima parola.
- **I VU meter di uscita leggono dopo Volume.** Non mostrano calibrazione e limiter.
- **I preset toccano i passi da 2 a 5,** e il limiter. I tuoi preset ricordano anche **Volume**.
- **A/B sostituisce i passi da 2 a 8** con l'originale, poi calibrazione e limiter agiscono come sempre.
- **Con Matrix Mixer** è la griglia a mixare, e i passi da 3 a 5 vengono saltati.
- **Ritardo audio** agisce al passo 9, con la calibrazione, quindi vale anche per l'originale in **A/B**. È lo stesso per tutti i preset e i siti.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Il pannello in breve

<p><img src="guide/it/panel.png" width="440" alt="Il pannello intero durante un upmix da stereo a 7.1"></p>

| Parte | Cosa fa |
|---|---|
| **VU meter ⧉** | Apre gli indicatori in [una finestra a parte](#finestra-vu-meter) |
| **A/B** | Passa al suono originale a pari volume, vedi [Confronto A/B](#confronto-ab) |
| **Attiva / Disattiva** | Avvia o ferma l'elaborazione in questa scheda. Annulla anche la scelta fissa per la scheda, vedi [Automatico](#automatico) |
| **Sorgente** | I canali che arrivano dalla pagina, con un indicatore ciascuno |
| **Uscita** | I canali mandati alla periferica, con un indicatore ciascuno. In cuffia leggi `7.1.4 → 2.0` e gli indicatori mostrano le dodici casse virtuali |
| Parola al centro | Cosa sta succedendo: **Upmix**, **Downmix**, **Matrix Mixer**, oppure **=** se non si rimescola nulla. Con **Volume costante** attivo, sotto compare la correzione in uso |
| Riga sotto | Lo stato attuale o un avviso, vedi [Messaggi](#messaggi) |

**Nomi dei canali**

| Nome | Cassa | Nome | Cassa |
|---|---|---|---|
| L, FL | Anteriore sinistra | R, FR | Anteriore destra |
| C, FC | Centrale | LFE | Canale del subwoofer |
| SL | Laterale sinistra | SR | Laterale destra |
| BL | Posteriore sinistra | BR | Posteriore destra |
| TFL | Alta anteriore sinistra | TFR | Alta anteriore destra |
| TBL | Alta posteriore sinistra | TBR | Alta posteriore destra |

Nel 5.1 le due casse surround sono SL e SR, anche se stanno dietro di te. Nel 4.0 sono BL e BR.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Configurazioni, passo per passo

Scegli la tua e fermati quando suona bene. Con più di due casse, prima [imposta il numero di canali](../README.it.md#imposta-il-numero-di-canali) nel sistema.

### Due casse

1. **Periferica di uscita:** Casse stereo.
2. Fai partire un film in 5.1. La parola al centro dovrebbe essere **Downmix**. Se c'è **=**, il sito o il programma sta già mandando stereo.
3. Voci basse: **Downmix > Centrale (dialoghi)** a 1, poi a 1,2.
4. Casse con buoni bassi: **Downmix > Subwoofer (LFE)** a 0,5.

### Cuffie

1. Spegni ogni altro surround virtuale: Windows Sonic, Dolby Atmos, DTS, o quello delle cuffie.
2. **Periferica di uscita:** Cuffie (7.1.4 virtuale). In **Uscita** dovresti leggere `7.1.4 → 2.0`.
3. Premi **A/B** qualche volta con una musica che conosci.
4. Troppa stanza attorno alla musica: **Upmix > Volume altezza** a 0,2 e **Volume posteriori** a 0,5. Per i film lasciali come sono.

### Casse 5.1 o 7.1

1. **Periferica di uscita:** Casse 5.1 o Casse 7.1. Controlla che **Uscita** mostri lo stesso numero.
2. Apri **Prova canali** e premi ogni pulsante. Se risponde la cassa sbagliata, sistema prima i cavi o le impostazioni del sistema.
3. Scorri in basso e fai la [calibrazione](#calibrazione-casse).
4. Metti musica stereo. Se i posteriori sono timidi, alza **Campo sonoro > Profondità** a 1,5.
5. Casse piccole: **Subwoofer > Reindirizzamento bassi** attivo, **Frequenza di taglio** da 100 a 120.

### Una soundbar

1. **Periferica di uscita:** Soundbar (5.1 / 7.1). Se **Uscita** resta su 2.0, il sistema vede solo lo stereo su quel collegamento.
2. Scegli il modo audio più neutro della soundbar, se ce l'ha. Il suo upmix e il nostro si sommerebbero.
3. Fai la **Prova canali**. Una barra senza casse posteriori riproduce SL e SR come può.
4. Usa la **Calibrazione** solo per i livelli, se la barra corregge già le distanze.

### 2.1, 3.0, 3.1, 4.1 o 5.0

1. Imposta il sistema su 5.1, anche se alcune casse non ci sono.
2. **Periferica di uscita:** il profilo corrispondente.
3. Senza subwoofer: alza **Downmix > Subwoofer (LFE)** a 0,5 per non perdere gli effetti bassi.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Periferica di uscita

<p><img src="img/layouts.it.svg" alt="Otto stanze viste dall'alto, dal 2.0 al 7.1.4, con la posizione e il nome di ogni cassa"></p>

Dice a Sweet Spot cosa mandare. Se la periferica accetta meno canali, l'uscita scende alla disposizione successiva e il pannello lo segnala.

| Profilo | Manda | Sceglilo per |
|---|---|---|
| **Casse stereo** | 2.0 | Due casse, o qualunque cosa accetti solo lo stereo. È la scelta iniziale |
| **Cuffie (7.1.4 virtuale)** | 2.0, ricavato da una stanza 7.1.4 virtuale | Cuffie normali |
| **Cuffie con 7.1 proprio** | 7.1, altrimenti 5.1, altrimenti 2.0 | Cuffie o driver che creano già il surround |
| **Casse 2.1** | 2.1, altrimenti 2.0 | Due casse e un subwoofer |
| **Casse 3.0** | 3.0, altrimenti 2.0 | Sinistra, centrale e destra |
| **Casse 3.1** | 3.1, altrimenti 2.0 | Una soundbar con centrale e subwoofer, ma senza posteriori |
| **Casse 4.0** | 4.0, altrimenti 2.0 | Quattro casse, senza centrale né subwoofer |
| **Casse 4.1** | 4.1, altrimenti 4.0 o 2.0 | Quattro casse e un subwoofer |
| **Casse 5.0** | 5.0, altrimenti 2.0 | Un impianto 5.1 senza subwoofer |
| **Casse 5.1** | 5.1, altrimenti 2.0 | Un impianto 5.1 |
| **Casse 7.1** | 7.1, altrimenti 5.1, altrimenti 2.0 | Un impianto 7.1 |
| **Soundbar (5.1 / 7.1)** | 7.1, altrimenti 5.1, altrimenti 2.0 | Una soundbar. A differenza di **Casse 7.1**, con il 5.1 non ti avvisa |
| **5.1.4 con canali in altezza** | 5.1.4, altrimenti 7.1, 5.1 o 2.0 | Una periferica che accetta 10 canali separati. Firefox si ferma al 7.1 |
| **7.1.4 con canali in altezza** | 7.1.4, altrimenti 5.1.4, 7.1, 5.1 o 2.0 | Una periferica che accetta 12 canali separati. Firefox si ferma al 7.1 |

**2.1, 3.0, 3.1, 4.1 e 5.0.** I browser non hanno un modo affidabile per mandare queste disposizioni, quindi Sweet Spot apre un flusso 5.1 e lascia mute le casse che mancano. Imposta il sistema su 5.1, anche se alcune casse non ci sono. Quello che avrebbero suonato non viene semplicemente buttato:

| Manca | Dove va il suo suono |
|---|---|
| Centrale | A sinistra e destra, al livello **Centrale (dialoghi)** |
| Surround | A sinistra e destra, al livello **Posteriori** |
| Subwoofer | A sinistra e destra, al livello **Subwoofer (LFE)**. Parte da 0: alzalo per non perdere gli effetti bassi |

Questi livelli sono nella scheda [Downmix](#downmix). Se il tuo impianto 2.1 ha un solo spinotto stereo, scegli **Casse stereo**: i bassi li separa da sé.

Le sorgenti con 3 canali sono lette come 3.0 e quelle con 5 come 5.0, perché così le usano i formati comuni.

**Il 7.1.4 virtuale.** Dodici casse virtuali stanno attorno alla testa: anteriori a 30°, laterali a 100°, posteriori a 145°, quattro sopra di te, più centrale e subwoofer. Come una testa sente ciascuna viene dalle [misure del MIT Media Lab](https://sound.media.mit.edu/resources/KEMAR.html). Metti **Volume altezza** a 0 se sopra non vuoi nulla. Lo stereo passa prima dall'upmix, quindi in cuffia funzionano le schede Upmix, Campo sonoro e Subwoofer. I livelli di anteriori, centrale e posteriori della scheda Downmix lì non hanno effetto, perché ogni canale ha la sua cassa virtuale.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Preset

Un preset imposta il suono in un colpo solo. Non tocca periferica, volume, ritardo audio, mixer, accesso all'audio e matrice. Tutti gli altri comandi tornano al valore iniziale, tranne quelli elencati qui.

| Preset | Cosa cambia | Adatto a |
|---|---|---|
| **Standard** | Niente: tutti i valori iniziali | Una base neutra |
| **Dialoghi chiari** | Upmix: Volume centrale 1. Campo sonoro: Immagine centrale 1. Downmix: Centrale 1,2, Posteriori 0,5 | Voci che si perdono |
| **Film** | Campo sonoro: Immagine centrale 1, Profondità 1,3. Downmix: Subwoofer 0,5. Subwoofer: Volume da upmix 0,7 | Film e serie |
| **Musica** | Upmix: Volume posteriori 0,6. Campo sonoro: Immagine centrale 0,3, Avvolgimento circolare 110. Downmix: Posteriori 0,6 | Un palco anteriore ampio |
| **Notte** | Upmix: Volume posteriori 0,4. Campo sonoro: Immagine centrale 1. Downmix: Centrale 1,3, Posteriori 0,4. Subwoofer: Volume 0,3, Volume da upmix 0 | Volume basso e vicini che dormono |

**I tuoi preset.** Trova il suono che ti piace, premi **＋** accanto all'elenco, scrivi un nome (fino a 40 caratteri) e premi **Salva**. I tuoi preset sono i primi della lista. Ricordano anche volume, mixer e matrice, ma non la periferica, l'accesso all'audio, il ritardo audio, il volume costante e la calibrazione. Per aggiornarne uno, sceglilo, cambia quello che vuoi e salvalo di nuovo con lo stesso nome. **✕** elimina quello scelto: ciò che senti non cambia, e i siti che lo usavano tornano al suono generale.

**Un preset per ogni sito.** Nella scheda [Automatico](#automatico) scegli **Preset su questo sito**. Da quel momento il pannello ti avvisa che il sito ha un suono suo, e ogni modifica fatta lì resta lì. Un asterisco nell'elenco dei siti indica che hai cambiato qualcosa dopo aver scelto il preset.

Il nome diventa **Personalizzato** appena cambi qualcosa. Con **Matrix Mixer** scelto, i preset non cambiano quello che senti.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Principale

<p><img src="guide/it/main.png" width="440" alt="Scheda Principale"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Volume** | da -24 a 12 dB | 0 | Livello finale di tutti i canali | L'upmix o il downmix suona più forte o più piano di quanto vuoi |
| **Ampiezza stereo** | da 0 a 2 | 1 | Allarga gli anteriori sinistro e destro. A 0 sono identici, a 2 la differenza è esagerata | Il fronte sembra stretto (prova da 1,2 a 1,5) o troppo largo |
| **Limiter (evita il clipping)** | attivo, spento | attivo | Abbassa per un istante i picchi che distorcerebbero | Lascialo attivo. Spegnilo solo se tieni livelli bassi e vuoi i picchi intatti |
| **Ritardo audio** | da 0 a 300 ms | 0 | Fa arrivare più tardi tutto il suono. Non può farlo arrivare prima | Senti le parole prima che le labbra si muovano |
| **Volume costante** | attivo, spento | spento | Tiene i programmi a un volume simile (vedi [sotto](#volume-costante)) | Pubblicità o nuovi video ti fanno saltare sul divano |
| **Volume di riferimento** | da -30 a -14 LUFS | -20 | Il volume a cui puntare. Più è alto, più suona forte | Con **Volume costante** attivo è tutto troppo piano o troppo forte |
| **Aumento massimo** | da 0 a 12 dB | 6 | Quanto si possono alzare i programmi deboli. A 0 si abbassano solo quelli forti | I video deboli restano deboli, o cresce il loro fruscio |
| **Mixer** | Channel Mixer, Matrix Mixer | Channel Mixer | Channel Mixer usa le schede Upmix, Campo sonoro, Downmix e Subwoofer. Matrix Mixer le ignora, insieme ad Ampiezza stereo, e usa solo la griglia | Ti serve un instradamento che i comandi normali non danno |
| **Accesso all'audio** | Automatico, Diretto, Cattura scheda | Automatico | Come si prende il suono dalla pagina (solo Chrome, vedi sotto) | Un sito resta muto o rifiuta |

**Funziona su tutti i siti, player incorporati compresi** è un permesso del browser, non un'impostazione del suono. Attivalo se un video arriva dal player di un altro sito, o se vuoi l'avvio automatico ovunque.

**Accesso all'audio nel dettaglio**

| Opzione | Canali | Note |
|---|---|---|
| **Automatico** | Il meglio disponibile | Prova prima Diretto, poi Cattura scheda |
| **Diretto** | Tutti quelli originali | Rifiutato se il sito serve l'audio da un altro dominio senza permesso |
| **Cattura scheda** | Al massimo stereo | Funziona su più siti, ma non ha un vero 5.1 da ridurre. Serve un clic ogni volta |

Firefox ha solo l'accesso diretto, quindi lì questa riga non c'è.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Volume costante

Misura il volume percepito come fanno le emittenti (ITU-R BS.1770) e lo sposta piano verso il riferimento.

- **Una pubblicità forte** scende in circa due secondi.
- **Una scena sussurrata** in un film resta sussurrata, a meno che duri più di circa 8 secondi.
- **Un nuovo video** viene misurato da capo, così il livello si assesta in fretta.
- **L'aumento si ferma prima che i picchi distorcano,** quindi non fa scattare il limiter.

Va d'accordo con gli altri comandi. **Normalizzazione automatica** e preset agiscono per primi e decidono l'equilibrio tra i canali; questo uniforma il risultato; poi si applica il tuo **Volume**, quindi se lo cambi la modifica non viene annullata. L'impostazione vale per tutti i siti e i preset.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Confronto A/B

Quasi sempre ciò che suona più forte sembra migliore. **A/B** riproduce il suono originale a pari volume, così giudichi l'effetto e non il volume. Premilo di nuovo per tornare indietro.

- **Tastiera:** `Alt+Shift+B`. Se la scheda è spenta, attiva Sweet Spot. Per cambiare i tasti, usa **Gestisci scorciatoie estensioni** nel menu a ingranaggio di `about:addons` in Firefox, o `chrome://extensions/shortcuts` in Chrome.
- **Con cosa confronti:** la sorgente così com'è, o un normale downmix standard se ha più canali delle tue casse.
- **Lascia suonare qualche secondo** dopo l'avvio o una modifica, perché i due volumi si misurano mentre ascolti.
- Se l'originale non si può alzare abbastanza senza distorcere, per un po' si abbassano entrambi. È normale.
- La calibrazione delle casse vale da entrambe le parti. Mentre senti l'originale, sull'icona compare **A/B**.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Upmix

Riempie le casse per cui la sorgente non ha un canale. Ciò che la sorgente ha già resta com'è. Funziona con ogni sorgente che ha meno canali dell'uscita, vedi [cosa nasce da cosa](#cosa-nasce-da-cosa).

<p><img src="guide/it/upmix.png" width="440" alt="Scheda Upmix"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Modalità** | Spento, Copia, Surround, Campo sonoro | Campo sonoro | Come si creano i canali in più (vedi sotto) | Vuoi un altro carattere, o nessun upmix |
| **Volume centrale** | da 0 a 2 | 0,7 | Livello del centrale ricavato da ciò che sinistro e destro hanno in comune | Le voci sono troppo basse o troppo alte |
| **Volume posteriori** | da 0 a 2 | 0,8 | Livello di laterali e posteriori | Il surround è timido, o ti distrae |
| **Anteriori nei posteriori** | da 0 a 1 | 0,2 | Aggiunge un po' di fronte ai canali surround | I posteriori suonano sottili o vuoti |
| **Posteriori negli anteriori** | da 0 a 1 | 0 | Riporta nel fronte il surround generato | Vuoi un fronte più pieno |
| **Inverti fase posteriori** | attivo, spento | spento | Ribalta il canale surround destro | I posteriori sembrano fermi in un punto, o i bassi dietro di te spariscono |
| **Volume altezza** | da 0 a 1 | 0,5 | Livello dei quattro canali dall'alto | L'altezza è troppo presente o troppo debole |
| **Ritardo posteriori** | da 0 a 40 ms | 0 | Fa arrivare il surround più tardi | I posteriori ti portano l'attenzione via dal fronte. Prova da 10 a 20 ms |

**Le modalità**

| Modalità | Come suona |
|---|---|
| **Spento** | Ogni canale suona solo nella sua cassa |
| **Copia** | Lo stesso stereo davanti e dietro, più un centrale. Riempie la stanza in modo uniforme |
| **Surround** | Dietro va ciò che cambia tra sinistro e destro: ambiente e riverbero |
| **Campo sonoro** | Ogni frequenza trova il suo posto, in base a livello e fase. È la modalità più precisa. Aggiunge circa 11 ms |

**Quali comandi usa ogni modalità**

| Comando | Copia | Surround | Campo sonoro |
|---|---|---|---|
| Volume centrale | ✓ | ✓ | usa Immagine centrale |
| Volume posteriori | ✓ | ✓ | ✓ |
| Anteriori nei posteriori | | ✓ | |
| Posteriori negli anteriori | ✓ | ✓ | |
| Inverti fase posteriori | ✓ | ✓ | |
| Volume altezza | ✓ | ✓ | ✓ |
| Ritardo posteriori | ✓ | ✓ | ✓ |

Due dettagli:

- **Volume altezza** richiede le cuffie con 7.1.4 virtuale, oppure il profilo **5.1.4** o **7.1.4 con canali in altezza** su una vera uscita a 10 o 12 canali. In Firefox agisce solo in cuffia.
- **Volume posteriori** agisce sul surround creato da Sweet Spot, non su quello di una sorgente 5.1. **Ritardo posteriori** agisce su entrambi.

### Cosa nasce da cosa

| Alla sorgente manca | Si ricava da |
|---|---|
| Il centrale (stereo, 4.0) | Ciò che anteriore sinistro e destro hanno in comune |
| Il surround (mono, stereo, 3.0) | L'ambiente tra anteriore sinistro e destro. Una sorgente 3.0 tiene il suo centrale |
| La seconda coppia surround (4.0, 5.0, 5.1 su 7.1) | La coppia che c'è: ciò che i due canali condividono va dietro di te, ciò che sta in uno solo resta da quel lato, l'ambiente va a entrambe le coppie |
| I canali in altezza | L'ambiente anteriore per il soffitto davanti, quello surround per il soffitto dietro. I suoni diretti, come le voci, restano giù |
| Il subwoofer | I bassi dei canali principali, al livello **Volume da upmix** della scheda Subwoofer |

Il mono resta al centro: non ha un ambiente da distribuire. Le coppie aggiunte hanno tempi leggermente diversi a ogni frequenza, così l'orecchio sente uno spazio e non lo stesso suono due volte.

**Come viene riconosciuta la sorgente.** Molti programmi mandano un flusso 5.1 o 7.1 qualunque cosa riproducano. Sweet Spot ascolta quali canali portano suono. I canali nuovi contano subito. Dopo una pausa lo stereo è riconosciuto in circa 0,3 secondi, senza pausa in circa uno. Da 7.1 o canali in altezza a 5.1 servono da uno a tre secondi. Il 3.0 e il 4.0 dentro un flusso più grande ne richiedono da 4 a 10, perché un film in 5.1 lascia spesso muto il surround per un po'. Il passaggio è una breve dissolvenza.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Campo sonoro

Regolazione fine della modalità **Campo sonoro**. Questi comandi non fanno nulla nelle altre modalità. Agiscono su ciò che si ricava dagli anteriori sinistro e destro, quindi non su una sorgente 5.1.

Immagina una stanza quadrata vista dall'alto, con te al centro. Ogni suono ha un posto, e questi comandi lo spostano.

<p><img src="img/sound-field.it.svg" alt="Sei piccole stanze, una per comando: immagine centrale, spostamento, profondità, avvolgimento, focalizzazione, separazione"></p>

<p><img src="guide/it/sound-field.png" width="440" alt="Scheda Campo sonoro"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Immagine centrale** | da 0 a 1 | 0,7 | Quanta parte del centro va alla vera cassa centrale. A 0 resta tra sinistra e destra | Alzala per il parlato, abbassala per un palco musicale più ampio |
| **Spostamento avanti / indietro** | da -1 a 1 | 0 | Sposta tutta la scena. Negativo va dietro di te, positivo va davanti | I posteriori sono quasi muti (prova -0,2) o troppo invadenti (prova 0,2) |
| **Profondità** | da 0 a 5 | 1 | Quanto il suono si allunga verso il retro. A 0 resta tutto davanti | Vuoi di più dalle casse posteriori. Prova da 1,5 a 2 |
| **Avvolgimento circolare** | da 0 a 360° | 90 | Quanto il palco anteriore si piega attorno a te. A 90 resta com'è, sotto si stringe, sopra porta i bordi ai lati | Vuoi stare dentro la musica. Prova da 110 a 150 |
| **Focalizzazione** | da -1 a 1 | 0 | Positiva porta i suoni verso le casse e il fronte. Negativa li scioglie nella stanza, con molto più surround | Alzala per la precisione, abbassala per l'atmosfera. Bastano piccoli passi |
| **Separazione anteriore** | da 0 a 2 | 1 | Apertura tra sinistra e destra davanti. A 0 va tutto al centro | Il palco anteriore è troppo stretto o troppo largo |
| **Separazione posteriore** | da 0 a 2 | 1 | Apertura tra sinistra e destra nel surround | I posteriori sembrano una cassa sola, o troppo lontani tra loro |

Nei sistemi 7.1 le due casse **posteriori** si dividono l'ambiente con le laterali. Alza **Profondità** per portare di più dietro di te.

Nel 4.0 non c'è una cassa centrale, quindi **Immagine centrale** non ha effetto.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Downmix

Riduce una sorgente a meno canali. Vengono ridistribuiti solo i canali che non hanno una cassa propria, dalla sorgente vera direttamente all'uscita vera, mai passando dallo stereo.

<p><img src="guide/it/downmix.png" width="440" alt="Scheda Downmix"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Modalità** | Adattivo, Standard | Adattivo | Come si sommano i canali (vedi sotto) | Non vuoi ritardo in più, o vuoi la somma semplice |
| **Anteriori** | da 0 a 2 | 1 | Livello degli anteriori originali | Musica ed effetti coprono le voci: abbassalo un po' |
| **Centrale (dialoghi)** | da 0 a 2 | 0,71 | Livello del centrale, dove di solito stanno i dialoghi dei film | Le voci sono basse. Prova da 1 a 1,3 |
| **Posteriori** | da 0 a 2 | 0,71 | Livello dei canali surround | L'ambiente copre le voci, o ne vuoi di più |
| **Subwoofer (LFE)** | da 0 a 2 | 0 | Livello del canale degli effetti bassi | Le tue casse reggono i bassi profondi. Prova 0,5, meno su quelle piccole |
| **Inverti fase posteriori** | attivo, spento | spento | Ribalta il surround prima di sommarlo al fronte | Il mix suona vuoto, o qualcosa sparisce |
| **Normalizzazione automatica** | attivo, spento | attivo | Abbassa tutto il mix perché la somma non superi il livello massimo | Il risultato è troppo basso e accetti un po' di limiter |

**Le modalità**

| Modalità | Cosa fa |
|---|---|
| **Adattivo** | Lavora su ogni frequenza. I suoni che due canali condividono vengono allineati prima di sommarli, così nulla si cancella, e il loro livello resta giusto, così nulla si accumula. I suoni senza legame si sommano come in Standard. Aggiunge circa 11 ms |
| **Standard** | La somma fissa, come nelle trasmissioni. Nessun ritardo. I suoni condivisi possono crescere fino a 6 dB, o sparire se un canale è invertito |

I livelli iniziali sono quelli di [ITU-R BS.775](https://www.itu.int/rec/R-REC-BS.775-4-202212-I/en): centrale e surround a -3 dB. Il modo adattivo è codice nostro.

Con i valori iniziali e la normalizzazione attiva, da 5.1 a stereo il suono scende di circa 7,7 dB. È il prezzo per non andare mai in sovraccarico. Se la spegni, tieni attivo il **Limiter**.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Subwoofer

Funziona quando l'uscita ha un canale subwoofer: 5.1, 7.1, 5.1.4, 7.1.4 e cuffie virtuali. Con lo stereo e il 4.0 non ha effetto.

<p><img src="guide/it/subwoofer.png" width="440" alt="Scheda Subwoofer"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Usa subwoofer** | attivo, spento | attivo | Manda i bassi al canale subwoofer. Da spento, quel canale va agli anteriori al livello **Subwoofer (LFE)** della scheda Downmix | Non hai un subwoofer. Alza anche quel livello: al valore iniziale 0 gli effetti bassi si perdono |
| **Volume** | da 0 a 2 | 1 | Livello degli effetti bassi della sorgente e dei bassi reindirizzati | I film rimbombano, o mancano di peso |
| **Volume da upmix** | da 0 a 2 | 0,5 | Livello dei bassi creati da una sorgente stereo | La musica chiede più o meno bassi dal subwoofer |
| **Reindirizzamento bassi** | attivo, spento | spento | Sposta i bassi profondi di tutte le casse nel subwoofer | Le tue casse sono piccole |
| **Frequenza di taglio** | da 40 a 200 Hz | 90 | I bassi sotto questo valore vanno al subwoofer, sia da upmix sia reindirizzati | Da 80 a 100 va bene quasi sempre, da 120 a 150 per casse molto piccole |
| **Lascia intatti i satelliti** | attivo, spento | spento | Con il reindirizzamento attivo, le casse conservano anche i loro bassi | Vuoi bassi da entrambi |

Quando è attivo, **Reindirizzamento bassi** prende il posto di **Volume da upmix**.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Matrix

Una griglia di instradamento libera. Funziona solo con **Mixer** impostato su **Matrix Mixer** nella scheda Principale.

<p><img src="guide/it/matrix.png" width="440" alt="Scheda Matrix con le uscite nelle righe e i canali della sorgente nelle colonne"></p>

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Ogni cella** | da -2 a 2 | 1 sulla diagonale, 0 altrove | Quanto del canale sorgente (colonna) va all'uscita (riga). I valori negativi ribaltano la fase | Vuoi un percorso tutto tuo |
| **Normalizzazione automatica** | attivo, spento | attivo | Abbassa tutto se una riga può superare il livello massimo | Il risultato è troppo basso |

- **Esempio: da 5.1 a stereo.** Nella riga FL metti FL 1, FC 0,71, SL 0,71. Nella riga FR metti FR 1, FC 0,71, SR 0,71.
- **Esempio: scambiare sinistra e destra.** Nella riga FL metti FL 0, FR 1. Nella riga FR metti FL 1, FR 0.
- Le righe delle casse che la tua uscita non ha vengono ignorate. TFL, TFR, TBL e TBR compaiono solo con i profili 5.1.4, 7.1.4 e cuffie.
- Una sorgente stereo ha solo le colonne FL e FR.
- **Volume** e **Limiter** restano attivi. Upmix, Campo sonoro, Downmix, Subwoofer e Ampiezza stereo no.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Automatico

Decide dove Sweet Spot parte da solo. Finché non cambi nulla qui, parte solo quando lo attivi tu.

<p><img src="guide/it/automatic.png" width="440" alt="Scheda Automatico con tre siti salvati"></p>

| Comando | Scelte | Iniziale | Cosa fa |
|---|---|---|---|
| **Questo sito** | Segui le regole, Sempre attivo, Sempre spento | Segui le regole | Ricorda una scelta per il sito attuale e i suoi sottodomini |
| **Preset su questo sito** | Come altrove, o qualsiasi preset | Come altrove | Dà al sito attuale un suono suo, vedi [Preset](#preset). Da solo non fa partire Sweet Spot: abbinalo a **Questo sito** |
| **Questa scheda** | Segui le regole, Sempre attivo, Sempre spento | Segui le regole | Fissa questa scheda, anche se ricarichi o cambi sito |
| **Altri siti** | Solo quando lo attivo io, Sempre attivo | Solo quando lo attivo io | Cosa fare dove non hai salvato nulla |
| **Siti salvati** | Segui le regole, Sempre attivo, Sempre spento | Elenco vuoto | Scrivi un nome come `example.com` e premi **Aggiungi**. Se un sito ha il suo preset, lo leggi sotto il nome. **✕** toglie il sito e il suo preset |
| **Consenti** | | Compare quando serve | Dà al browser il permesso richiesto dall'avvio automatico |

**Chi vince:** questa scheda, poi il pulsante principale sul sito attuale, poi il sito salvato, poi **Altri siti**. Se hai salvato sia `youtube.com` sia `music.youtube.com`, conta il più specifico.

**Per escludere pochi siti:** metti **Altri siti** su **Sempre attivo**, poi salva le eccezioni come **Sempre spento**.

**Quanto dura:** i siti salvati restano finché non li togli. La scelta per la scheda dura finché non la chiudi. Firefox la conserva anche quando ripristina la sessione; Chrome la dimentica alla chiusura del browser. In Firefox un'estensione caricata come temporanea perde tutte le impostazioni alla chiusura, quindi prima usa **Esporta**.

L'avvio automatico usa sempre l'accesso diretto, perché la cattura scheda richiede un clic.

### Permessi per l'avvio automatico

Per partire senza un clic serve l'accesso al sito. Il browser lo chiede quando scegli, e solo per ciò che serve:

| Scegli | Il browser chiede l'accesso a |
|---|---|
| Un sito **Sempre attivo** | Quel sito |
| Questa scheda, o gli altri siti, **Sempre attivo** | Tutti i siti |
| Qualsiasi cosa **Sempre spento** | Niente |
| Un player incorporato da un altro dominio | Tutti i siti, con l'interruttore in fondo alla scheda [Principale](#principale) |

Se hai rifiutato, **Consenti** lo chiede di nuovo.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Finestra VU meter

Il pannello si chiude quando fai clic altrove. Questa finestra resta aperta e segue la scheda da cui l'hai aperta.

<p><img src="guide/it/vu-meter.png" width="640" alt="Finestra VU meter con due canali in ingresso e otto in uscita"></p>

| Elemento | Significato |
|---|---|
| Barra | Livello medio, con i tempi di un VU meter (300 ms) |
| Linea | Picco più alto, trattenuto per 1,5 secondi. Diventa rossa al livello massimo |
| Numero in alto | Quel picco in dBFS. `–` significa sotto -60 |
| Colori | Verde fino a -18, giallo da -18 a -6, rosso sopra |

L'uscita è misurata dopo **Volume** e prima del **Limiter**. Lì una linea rossa vuol dire che il limiter sta lavorando: se succede spesso, abbassa **Volume**.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Prova canali

Riproduce un rumore su un canale di una sorgente 5.1, con le tue impostazioni attuali. Premi di nuovo un pulsante per fermarlo.

<p><img src="guide/it/channel-test.png" width="440" alt="Prova canali con il centrale in riproduzione"></p>

- La riga in alto mostra il percorso, per esempio `5.1 → 7.1`. Compare quando premi il primo pulsante. Il primo numero è sempre 5.1, perché la prova crea da sé la sorgente 5.1.
- Con un'uscita 7.1, SL e SR suonano anche dalle casse posteriori, a meno che la **Modalità** dell'upmix sia **Spento**.
- Con un'uscita stereo, **LFE** è muto con i valori iniziali. Per sentirlo alza **Subwoofer (LFE)** nella scheda Downmix.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Calibrazione casse

Sta nella metà inferiore della pagina Prova canali. Compensa le casse più vicine, più lontane o più deboli delle altre.

<p><img src="guide/it/calibration.png" width="440" alt="Calibrazione di un impianto 5.1, con la cassa laterale sinistra in riproduzione"></p>

| Comando | Intervallo | Iniziale | Cosa fa |
|---|---|---|---|
| **Nome della cassa** | | | Riproduce un rumore solo su quella cassa reale. Premi di nuovo per fermarlo |
| **Livello** | da -12 a 6 dB | 0 | Alza o abbassa quella cassa |
| **Ritardo** | da 0 a 30 ms | 0 | Fa suonare più tardi quella cassa |
| **Suona tutte a turno** | attivo, spento | spento | Passa alla cassa successiva ogni secondo e mezzo |
| **Azzera calibrazione** | | | Riporta a 0 livelli e ritardi di questa periferica |

1. Scegli la **Periferica di uscita** nel pannello, poi siediti dove ascolti di solito.
2. Premi **Suona tutte a turno** e regola ogni **Livello** finché le casse sembrano tutte ugualmente forti. Abbassare quelle forti è più sicuro che alzare quelle deboli.
3. Misura le distanze. La cassa più lontana resta a 0 ms; alle altre aggiungi 3 ms per ogni metro in meno.

| Più vicina della più lontana di | 0,5 m | 1 m | 1,5 m | 2 m | 3 m |
|---|---|---|---|---|---|
| **Ritardo** da impostare | 1,5 ms | 3 ms | 4,5 ms | 6 ms | 9 ms |

**Esempio:** anteriori a 3 m, posteriori a 1,5 m. Le posteriori sono più vicine di 1,5 m, quindi dai loro 4,5 ms.

La calibrazione è salvata per ogni profilo di **Periferica di uscita** e non cambia con preset e siti. Due periferiche con lo stesso profilo la condividono. Il **Ritardo posteriori** della scheda Upmix è una questione di gusto e si somma a questa. Se la soundbar o l'amplificatore correggono già le distanze, non correggerle due volte.

<div align="right"><a href="#indice">↑ Indice</a></div>

## Riga in basso

| Pulsante | Cosa fa |
|---|---|
| **Ripristina** | Riporta ogni comando del suono al valore iniziale, compresi volume, mixer, matrice e volume costante. Su un sito con un preset suo, toglie solo le modifiche fatte lì. Conserva periferica, lingua, preset, siti salvati e calibrazione |
| **Importa** | Carica un file creato con Esporta. Sostituisce le impostazioni attuali. Sostituisce anche preset, siti e calibrazione, se il file li contiene. I file delle versioni precedenti funzionano |
| **Esporta** | Salva impostazioni, preset, siti e calibrazione in `sweet-spot.json`. Nell'app lascia fuori periferiche e programmi |
| **Prova canali** | Apre la [prova canali](#prova-canali) |
| Lingua | 22 lingue. **Auto** segue il browser |

<div align="right"><a href="#indice">↑ Indice</a></div>

## Messaggi

| Messaggio | Cosa fare |
|---|---|
| Spento su questa scheda. | Premi **Attiva** |
| Accesso diretto: canali originali. | Niente, va tutto bene |
| Confronto: suono originale a pari volume. Premi di nuovo A/B per tornare indietro. | Premi **A/B** quando hai sentito abbastanza |
| Cattura scheda: Chrome dà al massimo lo stereo. | Niente, ma non aspettarti un vero 5.1 |
| Sorgente e uscita hanno gli stessi canali: niente da mixare. | Niente. Se ti aspettavi più canali, scegli un altro profilo |
| Pronto: parte quando la pagina riproduce audio. | Avvia la riproduzione |
| Qui è sempre spento, per tua scelta. | Cambialo nella scheda **Automatico**, o premi **Attiva** |
| Fai un clic sulla pagina per far partire l'audio. | Il browser vuole un clic prima di permettere il suono |
| Il browser vede … su questa periferica, quindi l'uscita è … | Imposta il numero di canali nel sistema, vedi il [README](../README.it.md#imposta-il-numero-di-canali) |
| Questa periferica accetta già … Se le cuffie creano il proprio 7.1, scegli quel profilo per non raddoppiare l'effetto. | Scegli **Cuffie con 7.1 proprio** se le tue lo fanno. Altrimenti ignoralo |
| Qui non trovo audio utilizzabile. Avvia la riproduzione e riprova. Se non va, il sito blocca l'accesso all'audio. | Avvia prima il video. Se non va ancora, in Chrome scegli **Cattura scheda** |
| Questa pagina non permette l'accesso diretto. Scegli Automatico o Cattura scheda. | Cambia **Accesso all'audio** nella scheda Principale |
| Non arriva alcun suono. Se non senti nulla, ricarica la pagina e scegli Cattura scheda. | Solo Chrome. Segui il consiglio; la scelta è nella scheda Principale |
| Non arriva alcun suono: il sito potrebbe bloccare l'elaborazione. Disattiva e ricarica la pagina. | Solo Firefox. Se succede sempre, salva il sito come **Sempre spento** |
| Questa pagina non può essere elaborata. | Le pagine del browser e i negozi di estensioni sono vietati |
| Questo file non contiene impostazioni valide. | Scegli un file creato con **Esporta** |

<div align="right"><a href="#indice">↑ Indice</a></div>

## Risolvi un problema

| Senti o vedi | Motivo probabile | Prova |
|---|---|---|
| Niente di niente | Il sito o il browser blocca il suono | Leggi la riga sotto gli indicatori e cercala nei [Messaggi](#messaggi) |
| Un'eco, o troppo di tutto | Il suono viene elaborato due volte | Escludi il browser dall'app, o spegni l'estensione. Spegni gli altri surround virtuali |
| Suonano solo le casse davanti | Il sistema offre solo lo stereo | Guarda **Uscita**. Se dice 2.0, [imposta il numero di canali](../README.it.md#imposta-il-numero-di-canali) |
| I posteriori si sentono appena | Dallo stereo lì va solo l'ambiente | Campo sonoro: **Profondità** da 1,5 a 2. Upmix: **Volume posteriori** 1 |
| Le voci si perdono | Il centrale è basso nel mix | Verso lo stereo: **Centrale (dialoghi)** 1,2. Verso 5.1 o più: **Immagine centrale** 1 |
| È tutto più basso di prima | **Normalizzazione automatica** lascia spazio alla somma | Alza **Volume**, con il **Limiter** attivo |
| Suono aspro o che pompa | Livello troppo alto | Abbassa **Volume** finché le linee dei VU meter di uscita non diventano più rosse |
| Il subwoofer tace | L'uscita non ha un canale subwoofer, o non gli arrivano bassi | Cerca **LFE** in **Uscita**, poi controlla **Usa subwoofer** e **Volume da upmix** |
| Dall'alto non arriva nulla | Periferica o browser non accettano canali in altezza | Servono il profilo 5.1.4 o 7.1.4, 10 o 12 canali e non Firefox, oppure le cuffie |
| Labbra e voci fuori tempo | L'elaborazione richiede tempo | Upmix **Surround**, Downmix **Standard**. Nell'app vedi [Labbra a tempo](desktop.it.md#labbra-a-tempo) |
| Un comando non cambia nulla | Appartiene a un'altra modalità | Guarda [quali schede contano](#da-dove-cominciare), e che **Mixer** sia su Channel Mixer |
| In Firefox è tutto tornato all'inizio | Un componente temporaneo perde le impostazioni | [Esporta prima di chiudere](install.it.md#firefox) |

<div align="right"><a href="#indice">↑ Indice</a></div>

## Ricette

Punti di partenza, poi regola a orecchio.

| Vuoi | Prova |
|---|---|
| Voci chiare, casse stereo, film in 5.1 | Preset **Dialoghi chiari**, oppure Downmix: Centrale 1,2, Posteriori 0,5 |
| Più suono da dietro con musica stereo | Campo sonoro: Profondità da 1,5 a 2. Upmix: Volume posteriori 1 |
| Voci che restano davanti | Campo sonoro: Immagine centrale 1, Spostamento avanti / indietro 0,1 |
| La stessa musica in tutta la stanza | Upmix: Modalità **Copia** |
| Bassi più solidi con casse piccole | Subwoofer: Reindirizzamento bassi attivo, Frequenza di taglio 120 |
| Meno ritardo tra immagine e suono | Upmix: Modalità **Surround**. Downmix: Modalità **Standard**. Entrambe evitano gli 11 ms |
| Tarda serata | Preset **Notte**, con **Volume costante** attivo |
| Film in un modo, musica in un altro | Dai a ogni sito il suo preset nella scheda Automatico |
| Una soundbar 3.1 | Periferica **Casse 3.1**, sistema impostato su 5.1 |

<div align="right"><a href="#indice">↑ Indice</a></div>

## Glossario

| Parola | Significato |
|---|---|
| **2.0, 5.1, 7.1.4** | Casse attorno a te, poi subwoofer, poi casse in alto. 7.1.4 vuol dire sette, uno e quattro |
| **Ambiente** | Ciò che cambia tra sinistra e destra: stanza, riverbero, applausi, pioggia |
| **Canale** | Un segnale separato, di solito destinato a una cassa |
| **Clipping** | La distorsione di un segnale che supera il livello massimo |
| **dB, dBFS** | I decibel misurano il livello. In dBFS lo 0 è il massimo per un segnale digitale |
| **Downmix** | Ridurre molti canali a meno canali |
| **Fase** | Il tempo di un'onda. Due suoni uguali in fase opposta si cancellano |
| **Frequenza di taglio** | La frequenza a cui il subwoofer prende il posto delle casse |
| **HRTF** | Come testa e orecchie cambiano un suono a seconda di dove arriva. È ciò che rende possibili le casse virtuali |
| **LFE** | Effetti a bassa frequenza: il canale dei bassi profondi, il ".1" |
| **LUFS** | Il volume come lo percepiscono le persone, mediato nel tempo |
| **Passthrough** | Il lettore manda il suono compresso così com'è, e lo decodifica la soundbar o l'amplificatore. Sweet Spot non può elaborarlo |
| **PCM** | Suono semplice, non compresso. È quello su cui lavora Sweet Spot |
| **Satelliti** | Le casse che non sono il subwoofer |
| **Upmix** | Creare più canali di quelli che ha la sorgente |

<div align="right"><a href="#indice">↑ Indice</a></div>
