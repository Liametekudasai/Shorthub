# ShortHub Desktop et Admin - prototype Tauri 2

Deux projets indépendants basés sur les HTML fournis.

## Compiler sur Windows 11
Installer Rust (cible MSVC), Visual Studio Build Tools (Desktop C++), Node.js LTS et WebView2 Runtime. Puis double-cliquer sur `compiler.bat` dans chaque projet. Les exécutables se trouvent dans `src-tauri\target\release`.

## Fonctionnement
- Sélection initiale des JSON via les boutons existants ; chemins mémorisés dans `%APPDATA%\ShortHub\paths.json`.
- Chargement automatique au démarrage suivant, sans autorisation de navigateur.
- Le portail n'écrit que le JSON personnel ; Admin peut écrire le JSON commun.
- Les dossiers sont ouverts dans l'Explorateur Windows.
- JSON enregistrés avec indentation de deux espaces.
- Les permissions Windows sur le partage restent la vraie protection contre les modifications.

## Limites du prototype
- Compilation et comportement Windows non testés dans cet environnement Linux.
- Pas encore de signature, d'extension navigateur ou de Native Messaging.
- La boîte de dialogue de création choisit un chemin ; l'écriture a lieu lors de l'enregistrement.
- Les deux applications partagent la configuration des chemins, mais ne synchronisent pas les changements en temps réel.
- Ne pas utiliser sur le JSON commun de production avant un test sur copie et une sauvegarde.
