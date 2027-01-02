### fr: machine-drafted, awaiting review by native speakers.

security-pin = Code PIN
security-password = Mot de passe
security-pin-desc = Un code à 6 chiffres. Rapide et pratique.
security-password-desc = Un mot de passe textuel. Plus sûr, mais plus long à saisir.
security-continue = Continuer

security-checking-pin = Vérification de votre code PIN…
security-checking-password = Vérification de votre mot de passe…
security-incorrect-pin = Code PIN incorrect, réessayez.
security-incorrect-password = Mot de passe incorrect, réessayez.
security-locked-minutes = Trop d’essais incorrects. Réessayez dans { $count } min.
security-locked-seconds = Trop d’essais incorrects. Réessayez dans { $count } s.
security-verify-failed = Vérification impossible

security-pin-rules = Saisissez un code PIN à 6 chiffres.
security-password-rules = Saisissez un mot de passe (4 caractères ou plus).
security-password-short = Trop court. Utilisez au moins 4 caractères.
security-create-pin = Créer un code PIN
security-create-password = Créer un mot de passe
security-confirm-pin = Confirmer le code PIN
security-confirm-password = Confirmer le mot de passe
security-reenter-pin = Saisissez à nouveau votre code PIN.
security-reenter-password = Saisissez à nouveau votre mot de passe.
security-mismatch-pin = Les codes PIN ne correspondent pas. Réessayez.
security-mismatch-password = Les mots de passe ne correspondent pas. Réessayez.

security-enable-title = Configurer le chiffrement
security-enable-text = Choisissez comment protéger vos données locales. Aucune récupération n’est possible si vous l’oubliez !
security-enabling = Activation du chiffrement
security-enabled = Chiffrement activé
security-enable-failed = Échec du chiffrement
security-enable-failed-text = Impossible d’activer le chiffrement : { $error }

security-disable-title = Désactiver le chiffrement ?
security-disable-text = Cela déchiffrera toutes vos données locales et supprimera la protection par code PIN.<br><br><b>Vos messages et vos clés seront stockés en clair.</b><br><br>C’est utile pour démarrer l’application plus vite sur des appareils personnels, mais cela réduit la sécurité si votre appareil est perdu ou volé.
security-disable-enter-pin = Saisir le code PIN
security-disable-enter-password = Saisir le mot de passe
security-disable-lead-pin = Saisissez votre code PIN pour désactiver le chiffrement local.
security-disable-lead-password = Saisissez votre mot de passe pour désactiver le chiffrement local.
security-disabling = Désactivation du chiffrement
security-disabled = Chiffrement désactivé
security-disable-failed = Échec du déchiffrement
security-disable-failed-text = Impossible de désactiver le chiffrement : { $error }

security-current-pin = Saisir le code PIN actuel
security-current-password = Saisir le mot de passe actuel
security-current-lead-pin = Saisissez votre code PIN actuel pour continuer.
security-current-lead-password = Saisissez votre mot de passe actuel pour continuer.
security-change-pin = Changer le code PIN
security-change-password = Changer le mot de passe
security-change-text = Choisissez comment déverrouiller Vector, puis un nouveau code PIN ou mot de passe.
security-changing = Changement du mode de déverrouillage
security-changed = Mode de déverrouillage mis à jour
security-change-failed = Impossible de changer le chiffrement
security-change-failed-text = Impossible de changer le mode de déverrouillage : { $error }

security-preparing = Préparation…
security-phase-decrypting = Déchiffrement des messages… { $done } / { $total }
security-phase-encrypting = Chiffrement des messages… { $done } / { $total }
security-phase-rekeying = Rechiffrement des messages… { $done } / { $total }
security-phase-finalizing = Finalisation…
security-dont-close = Ne fermez pas l’application pendant cette opération

security-keys-ask = Afficher les clés privées ?
security-keys-title = Vos clés
security-keys-enter = Afficher les clés privées
security-keys-lead-pin = Saisissez votre code PIN pour afficher vos clés.
security-keys-lead-password = Saisissez votre mot de passe pour afficher vos clés.
security-keys-transfer = Se connecter sur un autre appareil
security-keys-transfer-hint = Pour utiliser Vector sur un autre appareil, utilisez plutôt <b>{ $button }</b>. C’est plus rapide, et vos clés ne quittent jamais cet appareil sous une forme que quelqu’un d’autre pourrait lire.
security-keys-warning = N’affichez vos clés que pour en garder une copie hors ligne ou les utiliser dans une autre application Nostr. Quiconque les voit peut lire vos messages et agir à votre place.
security-keys-proceed = Afficher les clés quand même
security-keys-lead = Vos clés sont votre compte. Quiconque les possède peut lire vos messages et parler à votre place. <b>Notez-les sur papier et ne les partagez jamais.</b>
security-keys-seed = Phrase de récupération
security-keys-nsec = Clé privée
security-keys-copy = Copier
security-keys-reveal = Toucher pour révéler
security-keys-done = Terminé
security-keys-moving = Vous changez d’appareil ? Connectez-vous plutôt là-bas avec un code
security-export-failed = Échec de l’export

security-migration-running = Un changement est déjà en cours
security-wait-for-change = Attendez la fin du changement de chiffrement
security-not-enabled = Le chiffrement local n’est pas activé
security-already-enabled = Le chiffrement est déjà activé
security-account-changed = Le compte a changé, rien n’a été modifié
security-export-external = Ceci est un compte à signataire externe. Votre clé d’identité se trouve dans votre application de signature, jamais sur cet appareil : il n’y a donc rien à exporter ici.
security-export-account-changed = Le compte a changé, rien n’a donc été exporté

security-rekey-starting = Démarrage…
security-rekey-keep-open = Ne fermez pas l’application pendant cette opération

security-biometric-offer-title = Protéger par biométrie ?
security-biometric-offer-text = Déverrouillez Vector avec votre empreinte, votre visage ou le code de votre appareil. Aucun code PIN Vector à retenir.<br><br>Choisissez Annuler pour définir plutôt un code PIN ou un mot de passe.
security-use-biometrics = Utiliser la biométrie
security-biometric-warning-title = Avant de continuer
security-biometric-warning-text = Vector sera protégé par le verrouillage d’écran de votre appareil : empreinte, visage ou code de l’appareil.<br><br><b>Ne supprimez pas le verrouillage d’écran de votre téléphone sans avoir d’abord désactivé le chiffrement local dans Vector</b>, sinon cet appareil perd l’accès à ses données chiffrées et vous devrez vous reconnecter avec vos clés.<br><br>Changer votre code ou ajouter des empreintes est toujours sans risque.
security-biometric-rejected = Le capteur biométrique a rejeté la clé, réessayez
security-biometric-failed = Impossible d’activer la biométrie
security-switch-credential-title = Passer au code PIN ou au mot de passe
security-switch-credential-text = Choisissez le code PIN ou le mot de passe qui déverrouillera Vector désormais. En cas d’oubli, aucune récupération n’est possible !
security-switch-biometric-lead-pin = Saisissez votre code PIN actuel pour passer au déverrouillage biométrique.
security-switch-biometric-lead-password = Saisissez votre mot de passe actuel pour passer au déverrouillage biométrique.
security-now-biometric = Déverrouillage désormais par biométrie
security-switch-failed = Changement impossible
