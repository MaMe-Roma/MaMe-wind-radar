"""Confronto tra la versione pubblicata e quella nuova: legge l'oggetto D dai due report.html,
scritti sulle stesse risposte dei siti e allo stesso istante.

Uso: python confronta_versioni.py report-pubblicata.html report-nuova.html
Si confrontano tutti i campi che ci sono in tutte e due le versioni, per tutti gli spot (Vigna di Valle compresa);
liste di spot e stazioni si abbinano per id. I campi e gli spot nuovi si elencano come novita', senza errore.
Non si confrontano versione e data della versione, i secondi di risposta delle stazioni (lenta) e l'esito della
scrittura e della copia per il telefono. Degli errori conta che ci siano in tutte e due.
Nel registro solo i nomi dei campi, non i dati.
"""
import json
import re
import sys

SALTA = {'versione', 'dataVersione', 'scrittura', 'copia', 'lenta'}
diff, nuovi, contati = [], set(), [0]


def leggi(file):
    h = open(file, encoding='utf-8-sig').read()
    m = re.search(r'var D = (.*?);\r?\n\(function', h, re.S)
    if not m:
        sys.exit(f'oggetto D non trovato in {file}')
    return json.loads(m.group(1))


def norma(via):
    return re.sub(r'\[[^\]]*\]', '[]', via)


def per_id(x):
    return isinstance(x, list) and x and all(isinstance(e, dict) and 'id' in e for e in x)


def uguale(a, b, via):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k in SALTA:
                continue
            if k not in b:
                diff.append(f'{via}.{k}: c\'e\' solo nella pubblicata')
                continue
            if k not in a:
                nuovi.add(norma(f'{via}.{k}'))
                continue
            if k == 'errore' or k.endswith('Errore'):
                if bool(a[k]) != bool(b[k]):
                    diff.append(f'{via}.{k}: errore solo in una delle due')
                continue
            uguale(a[k], b[k], f'{via}.{k}')
        return
    if per_id(a) and per_id(b):
        ia, ib = {e['id']: e for e in a}, {e['id']: e for e in b}
        for i in ia:
            if i in ib:
                uguale(ia[i], ib[i], f'{via}[{i}]')
            else:
                diff.append(f'{via}[{i}]: c\'e\' solo nella pubblicata')
        for i in ib:
            if i not in ia:
                nuovi.add(f'{via}[{i}]')
        return
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            diff.append(f'{via}: {len(a)} elementi nella pubblicata, {len(b)} nella nuova')
        for i, (x, y) in enumerate(zip(a, b)):
            uguale(x, y, f'{via}[{i}]')
        return
    contati[0] += 1
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool) and not isinstance(b, bool):
        if abs(a - b) > 1e-9:
            diff.append(f'{via}: numero diverso')
        return
    if a != b:
        diff.append(f'{via}: valore diverso')


def main():
    a, b = leggi(sys.argv[1]), leggi(sys.argv[2])
    uguale(a, b, 'D')
    spot = [s['id'] for s in a.get('spot', [])]
    firing = sum(1 for s in a.get('spot', []) for g in s.get('giorni', []) if g.get('firing'))
    print(f'Spot confrontati: {len(spot)} ({", ".join(spot)}); giorni con firing: {firing}')
    print(f'Valori confrontati: {contati[0]}; differenze: {len(diff)}')
    if nuovi:
        print('Novita\' della versione nuova (non confrontate): ' + ', '.join(sorted(nuovi)))
    for d in diff[:60]:
        print('  ' + d)
    attese = {}
    for r in open(__file__.replace('confronta_versioni.py', 'differenze-attese.txt'), encoding='utf-8'):
        if '|' in r and not r.startswith('#'):
            v, m = r.split('|', 1)
            attese[v.strip()] = m.strip()
    if diff and b.get('versione') in attese:
        print(f"Differenze attese per la {b['versione']}: {attese[b['versione']]}")
        sys.exit(0)
    sys.exit(1 if diff else 0)


main()
