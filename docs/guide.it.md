<div align="center">

<img src="../icons/128.png" width="72" alt="Icona di Sweet Spot">

# Guida a Sweet Spot

Ogni sezione dell'estensione e ogni comando che contiene.

[English](guide.md) · **Italiano** · [← README](../README.it.md)

</div>

Questa guida descrive la versione 0.6.0. Nomi, intervalli e valori iniziali sono quelli che vedi nel pannello. A seconda del browser, i decimali possono apparire con il punto o con la virgola.

## Indice

- [Da dove cominciare](#da-dove-cominciare)
- [Il pannello in breve](#il-pannello-in-breve)
- [Periferica di uscita](#periferica-di-uscita)
- [Preset](#preset)
- [Principale](#principale)
- [Volume costante](#volume-costante)
- [Confronto A/B](#confronto-ab)
- [Upmix](#upmix)
- [Campo sonoro](#campo-sonoro)
- [Downmix](#downmix)
- [Subwoofer](#subwoofer)
- [Matrix](#matrix)
- [Automatico](#automatico)
- [Finestra VU meter](#finestra-vu-meter)
- [Prova canali](#prova-canali)
- [Calibrazione casse](#calibrazione-casse)
- [Riga in basso](#riga-in-basso)
- [Messaggi](#messaggi)
- [Ricette](#ricette)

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

Le modifiche si sentono subito e si salvano da sole. **Fai doppio clic su un cursore** per riportarlo al valore iniziale.

## Il pannello in breve

<img src="guide/it/panel.png" width="440" alt="Il pannello intero durante un upmix da stereo a 7.1">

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

## Periferica di uscita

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

## Preset

Un preset imposta il suono in un colpo solo. Non tocca periferica, volume, mixer, accesso all'audio e matrice. Tutti gli altri comandi tornano al valore iniziale, tranne quelli elencati qui.

| Preset | Cosa cambia | Adatto a |
|---|---|---|
| **Standard** | Niente: tutti i valori iniziali | Una base neutra |
| **Dialoghi chiari** | Upmix: Volume centrale 1. Campo sonoro: Immagine centrale 1. Downmix: Centrale 1,2, Posteriori 0,5 | Voci che si perdono |
| **Film** | Campo sonoro: Immagine centrale 1, Profondità 1,3. Downmix: Subwoofer 0,5. Subwoofer: Volume da upmix 0,7 | Film e serie |
| **Musica** | Upmix: Volume posteriori 0,6. Campo sonoro: Immagine centrale 0,3, Avvolgimento circolare 110. Downmix: Posteriori 0,6 | Un palco anteriore ampio |
| **Notte** | Upmix: Volume posteriori 0,4. Campo sonoro: Immagine centrale 1. Downmix: Centrale 1,3, Posteriori 0,4. Subwoofer: Volume 0,3, Volume da upmix 0 | Volume basso e vicini che dormono |

**I tuoi preset.** Trova il suono che ti piace, premi **＋** accanto all'elenco, scrivi un nome e premi **Salva**. I tuoi preset sono i primi della lista. Ricordano anche volume, mixer e matrice, ma non la periferica, l'accesso all'audio, il volume costante e la calibrazione. Per aggiornarne uno, sceglilo, cambia quello che vuoi e salvalo di nuovo con lo stesso nome. **✕** elimina quello scelto: ciò che senti non cambia, e i siti che lo usavano tornano al suono generale.

**Un preset per ogni sito.** Nella scheda [Automatico](#automatico) scegli **Preset su questo sito**. Da quel momento il pannello ti avvisa che il sito ha un suono suo, e ogni modifica fatta lì resta lì. Un asterisco nell'elenco dei siti indica che hai cambiato qualcosa dopo aver scelto il preset.

Il nome diventa **Personalizzato** appena cambi qualcosa. Con **Matrix Mixer** scelto, i preset non cambiano quello che senti.

## Principale

<img src="guide/it/main.png" width="440" alt="Scheda Principale">

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Volume** | da -24 a 12 dB | 0 | Livello finale di tutti i canali | L'upmix o il downmix suona più forte o più piano di quanto vuoi |
| **Ampiezza stereo** | da 0 a 2 | 1 | Allarga gli anteriori sinistro e destro. A 0 sono identici, a 2 la differenza è esagerata | Il fronte sembra stretto (prova da 1,2 a 1,5) o troppo largo |
| **Limiter (evita il clipping)** | attivo, spento | attivo | Abbassa per un istante i picchi che distorcerebbero | Lascialo attivo. Spegnilo solo se tieni livelli bassi e vuoi i picchi intatti |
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

## Volume costante

Misura il volume percepito come fanno le emittenti (ITU-R BS.1770) e lo sposta piano verso il riferimento.

- **Una pubblicità forte** scende in circa due secondi.
- **Una scena sussurrata** in un film resta sussurrata, a meno che duri più di circa 8 secondi.
- **Un nuovo video** viene misurato da capo, così il livello si assesta in fretta.
- **L'aumento si ferma prima che i picchi distorcano,** quindi non fa scattare il limiter.

Va d'accordo con gli altri comandi. **Normalizzazione automatica** e preset agiscono per primi e decidono l'equilibrio tra i canali; questo uniforma il risultato; poi si applica il tuo **Volume**, quindi se lo cambi la modifica non viene annullata. L'impostazione vale per tutti i siti e i preset.

## Confronto A/B

Quasi sempre ciò che suona più forte sembra migliore. **A/B** riproduce il suono originale a pari volume, così giudichi l'effetto e non il volume. Premilo di nuovo per tornare indietro.

- **Tastiera:** `Alt+Shift+B`. Se la scheda è spenta, attiva Sweet Spot. Per cambiare i tasti, usa **Gestisci scorciatoie estensioni** nel menu a ingranaggio di `about:addons` in Firefox, o `chrome://extensions/shortcuts` in Chrome.
- **Con cosa confronti:** la sorgente così com'è, o un normale downmix standard se ha più canali delle tue casse.
- **Lascia suonare qualche secondo** dopo l'avvio o una modifica, perché i due volumi si misurano mentre ascolti.
- Se l'originale non si può alzare abbastanza senza distorcere, per un po' si abbassano entrambi. È normale.
- La calibrazione delle casse vale da entrambe le parti. Mentre senti l'originale, sull'icona compare **A/B**.

## Upmix

Riempie le casse per cui la sorgente non ha un canale. Ciò che la sorgente ha già resta com'è. Funziona con ogni sorgente che ha meno canali dell'uscita, vedi [cosa nasce da cosa](#cosa-nasce-da-cosa).

<img src="guide/it/upmix.png" width="440" alt="Scheda Upmix">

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
| **Campo sonoro** | Ogni frequenza trova il suo posto, in base a livello e fase. È la modalità più precisa. Aggiunge circa 43 ms |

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

## Campo sonoro

Regolazione fine della modalità **Campo sonoro**. Questi comandi non fanno nulla nelle altre modalità. Agiscono su ciò che si ricava dagli anteriori sinistro e destro, quindi non su una sorgente 5.1.

Immagina una stanza quadrata vista dall'alto, con te al centro. Ogni suono ha un posto, e questi comandi lo spostano.

<img src="guide/it/sound-field.png" width="440" alt="Scheda Campo sonoro">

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

## Downmix

Riduce una sorgente a meno canali. Vengono ridistribuiti solo i canali che non hanno una cassa propria, dalla sorgente vera direttamente all'uscita vera, mai passando dallo stereo.

<img src="guide/it/downmix.png" width="440" alt="Scheda Downmix">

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
| **Adattivo** | Lavora su ogni frequenza. I suoni che due canali condividono vengono allineati prima di sommarli, così nulla si cancella, e il loro livello resta giusto, così nulla si accumula. I suoni senza legame si sommano come in Standard. Aggiunge circa 43 ms |
| **Standard** | La somma fissa, come nelle trasmissioni. Nessun ritardo. I suoni condivisi possono crescere fino a 6 dB, o sparire se un canale è invertito |

I livelli iniziali sono quelli di [ITU-R BS.775](https://www.itu.int/rec/R-REC-BS.775-4-202212-I/en): centrale e surround a -3 dB. Il modo adattivo segue l'idea del decoder MPEG-H, descritta in [questo brevetto sul downmix senza filtro a pettine](https://patents.google.com/patent/US10937435); il codice è nostro.

Con i valori iniziali e la normalizzazione attiva, da 5.1 a stereo il suono scende di circa 7,7 dB. È il prezzo per non andare mai in sovraccarico. Se la spegni, tieni attivo il **Limiter**.

## Subwoofer

Funziona quando l'uscita ha un canale subwoofer: 5.1, 7.1, 5.1.4, 7.1.4 e cuffie virtuali. Con lo stereo e il 4.0 non ha effetto.

<img src="guide/it/subwoofer.png" width="440" alt="Scheda Subwoofer">

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Usa subwoofer** | attivo, spento | attivo | Manda i bassi al canale subwoofer. Da spento, quel canale va agli anteriori al livello **Subwoofer (LFE)** della scheda Downmix | Non hai un subwoofer. Alza anche quel livello: al valore iniziale 0 gli effetti bassi si perdono |
| **Volume** | da 0 a 2 | 1 | Livello degli effetti bassi della sorgente e dei bassi reindirizzati | I film rimbombano, o mancano di peso |
| **Volume da upmix** | da 0 a 2 | 0,5 | Livello dei bassi creati da una sorgente stereo | La musica chiede più o meno bassi dal subwoofer |
| **Reindirizzamento bassi** | attivo, spento | spento | Sposta i bassi profondi di tutte le casse nel subwoofer | Le tue casse sono piccole |
| **Frequenza di taglio** | da 40 a 200 Hz | 90 | I bassi sotto questo valore vanno al subwoofer, sia da upmix sia reindirizzati | Da 80 a 100 va bene quasi sempre, da 120 a 150 per casse molto piccole |
| **Lascia intatti i satelliti** | attivo, spento | spento | Con il reindirizzamento attivo, le casse conservano anche i loro bassi | Vuoi bassi da entrambi |

Quando è attivo, **Reindirizzamento bassi** prende il posto di **Volume da upmix**.

## Matrix

Una griglia di instradamento libera. Funziona solo con **Mixer** impostato su **Matrix Mixer** nella scheda Principale.

<img src="guide/it/matrix.png" width="440" alt="Scheda Matrix con le uscite nelle righe e i canali della sorgente nelle colonne">

| Comando | Intervallo | Iniziale | Cosa fa | Quando cambiarlo |
|---|---|---|---|---|
| **Ogni cella** | da -2 a 2 | 1 sulla diagonale, 0 altrove | Quanto del canale sorgente (colonna) va all'uscita (riga). I valori negativi ribaltano la fase | Vuoi un percorso tutto tuo |
| **Normalizzazione automatica** | attivo, spento | attivo | Abbassa tutto se una riga può superare il livello massimo | Il risultato è troppo basso |

- **Esempio: da 5.1 a stereo.** Nella riga FL metti FL 1, FC 0,71, SL 0,71. Nella riga FR metti FR 1, FC 0,71, SR 0,71.
- **Esempio: scambiare sinistra e destra.** Nella riga FL metti FL 0, FR 1. Nella riga FR metti FL 1, FR 0.
- Le righe delle casse che la tua uscita non ha vengono ignorate. TFL, TFR, TBL e TBR compaiono solo con i profili 5.1.4, 7.1.4 e cuffie.
- Una sorgente stereo ha solo le colonne FL e FR.
- **Volume** e **Limiter** restano attivi. Upmix, Campo sonoro, Downmix, Subwoofer e Ampiezza stereo no.

## Automatico

Decide dove Sweet Spot parte da solo. Finché non cambi nulla qui, parte solo quando lo attivi tu.

<img src="guide/it/automatic.png" width="440" alt="Scheda Automatico con tre siti salvati">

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

## Finestra VU meter

Il pannello si chiude quando fai clic altrove. Questa finestra resta aperta e segue la scheda da cui l'hai aperta.

<img src="guide/it/vu-meter.png" width="640" alt="Finestra VU meter con due canali in ingresso e otto in uscita">

| Elemento | Significato |
|---|---|
| Barra | Livello medio, con i tempi di un VU meter (300 ms) |
| Linea | Picco più alto, trattenuto per 1,5 secondi. Diventa rossa al livello massimo |
| Numero in alto | Quel picco in dBFS. `–` significa sotto -60 |
| Colori | Verde fino a -18, giallo da -18 a -6, rosso sopra |

L'uscita è misurata dopo **Volume** e prima del **Limiter**. Lì una linea rossa vuol dire che il limiter sta lavorando: se succede spesso, abbassa **Volume**.

## Prova canali

Riproduce un rumore su un canale di una sorgente 5.1, con le tue impostazioni attuali. Premi di nuovo un pulsante per fermarlo.

<img src="guide/it/channel-test.png" width="440" alt="Prova canali con il centrale in riproduzione">

- La riga in alto mostra il percorso, per esempio `5.1 → 7.1`. Compare quando premi il primo pulsante. Il primo numero è sempre 5.1, perché la prova crea da sé la sorgente 5.1.
- Con un'uscita 7.1, SL e SR suonano anche dalle casse posteriori, a meno che la **Modalità** dell'upmix sia **Spento**.
- Con un'uscita stereo, **LFE** è muto con i valori iniziali. Per sentirlo alza **Subwoofer (LFE)** nella scheda Downmix.

## Calibrazione casse

Sta nella metà inferiore della pagina Prova canali. Compensa le casse più vicine, più lontane o più deboli delle altre.

<img src="guide/it/calibration.png" width="440" alt="Calibrazione di un impianto 5.1, con la cassa laterale sinistra in riproduzione">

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

**Esempio:** anteriori a 3 m, posteriori a 1,5 m. Le posteriori sono più vicine di 1,5 m, quindi dai loro 4,5 ms.

La calibrazione è salvata per ogni periferica di uscita e non cambia con preset e siti. Il **Ritardo posteriori** della scheda Upmix è una questione di gusto e si somma a questa. Se la soundbar o l'amplificatore correggono già le distanze, non correggerle due volte.

## Riga in basso

| Pulsante | Cosa fa |
|---|---|
| **Ripristina** | Riporta ogni comando del suono al valore iniziale, compresi volume, mixer, matrice e volume costante. Su un sito con un preset suo, toglie solo le modifiche fatte lì. Conserva periferica, lingua, preset, siti salvati e calibrazione |
| **Importa** | Carica un file creato con Esporta. Sostituisce le impostazioni attuali. Sostituisce anche preset, siti e calibrazione, se il file li contiene. I file delle versioni precedenti funzionano |
| **Esporta** | Salva impostazioni, preset, siti e calibrazione in `sweet-spot.json` |
| **Prova canali** | Apre la [prova canali](#prova-canali) |
| Lingua | 22 lingue. **Auto** segue il browser |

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

## Ricette

Punti di partenza, poi regola a orecchio.

| Vuoi | Prova |
|---|---|
| Voci chiare, casse stereo, film in 5.1 | Preset **Dialoghi chiari**, oppure Downmix: Centrale 1,2, Posteriori 0,5 |
| Più suono da dietro con musica stereo | Campo sonoro: Profondità da 1,5 a 2. Upmix: Volume posteriori 1 |
| Voci che restano davanti | Campo sonoro: Immagine centrale 1, Spostamento avanti / indietro 0,1 |
| La stessa musica in tutta la stanza | Upmix: Modalità **Copia** |
| Bassi più solidi con casse piccole | Subwoofer: Reindirizzamento bassi attivo, Frequenza di taglio 120 |
| Meno ritardo tra immagine e suono | Upmix: Modalità **Surround**. Downmix: Modalità **Standard**. Entrambe evitano i 43 ms |
| Tarda serata | Preset **Notte**, con **Volume costante** attivo |
| Film in un modo, musica in un altro | Dai a ogni sito il suo preset nella scheda Automatico |
| Una soundbar 3.1 | Periferica **Casse 3.1**, sistema impostato su 5.1 |
