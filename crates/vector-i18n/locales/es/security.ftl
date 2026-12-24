### es: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Contraseña
security-pin-desc = Un código de 6 dígitos. Rápido y cómodo.
security-password-desc = Una contraseña de texto. Más segura, pero más lenta de introducir.
security-continue = Continuar

security-checking-pin = Comprobando tu PIN…
security-checking-password = Comprobando tu contraseña…
security-incorrect-pin = PIN incorrecto, inténtalo de nuevo.
security-incorrect-password = Contraseña incorrecta, inténtalo de nuevo.
security-locked-minutes = Demasiados intentos fallidos. Inténtalo de nuevo en { $count } min.
security-locked-seconds = Demasiados intentos fallidos. Inténtalo de nuevo en { $count } s.
security-verify-failed = No se pudo verificar

security-pin-rules = Introduce un PIN de 6 dígitos.
security-password-rules = Introduce una contraseña (4 o más caracteres).
security-password-short = Demasiado corta. Usa al menos 4 caracteres.
security-create-pin = Crear PIN
security-create-password = Crear contraseña
security-confirm-pin = Confirmar PIN
security-confirm-password = Confirmar contraseña
security-reenter-pin = Vuelve a introducir tu PIN.
security-reenter-password = Vuelve a introducir tu contraseña.
security-mismatch-pin = Los PIN no coinciden. Inténtalo de nuevo.
security-mismatch-password = Las contraseñas no coinciden. Inténtalo de nuevo.

security-enable-title = Configurar cifrado
security-enable-text = Elige cómo proteger tus datos locales. ¡Si lo olvidas, no hay forma de recuperarlo!
security-enabling = Activando cifrado
security-enabled = Cifrado activado
security-enable-failed = Falló el cifrado
security-enable-failed-text = No se pudo activar el cifrado: { $error }

security-disable-title = ¿Desactivar el cifrado?
security-disable-text = Esto descifrará todos tus datos locales y quitará la protección con PIN.<br><br><b>Tus mensajes y claves se guardarán en texto plano.</b><br><br>Es útil para que la app arranque más rápido en dispositivos personales, pero reduce la seguridad si pierdes el dispositivo o te lo roban.
security-disable-enter-pin = Introduce el PIN
security-disable-enter-password = Introduce la contraseña
security-disable-lead-pin = Introduce tu PIN para desactivar el cifrado local.
security-disable-lead-password = Introduce tu contraseña para desactivar el cifrado local.
security-disabling = Desactivando cifrado
security-disabled = Cifrado desactivado
security-disable-failed = Falló el descifrado
security-disable-failed-text = No se pudo desactivar el cifrado: { $error }

security-current-pin = Introduce el PIN actual
security-current-password = Introduce la contraseña actual
security-current-lead-pin = Introduce tu PIN actual para continuar.
security-current-lead-password = Introduce tu contraseña actual para continuar.
security-change-pin = Cambiar PIN
security-change-password = Cambiar contraseña
security-change-text = Elige un nuevo tipo de seguridad y una nueva credencial.
security-changing = Cambiando credencial
security-changed = Método de desbloqueo actualizado
security-change-failed = Falló el recifrado
security-change-failed-text = No se pudo cambiar la credencial: { $error }

security-preparing = Preparando...
security-phase-decrypting = Descifrando mensajes... { $done } / { $total }
security-phase-encrypting = Cifrando mensajes... { $done } / { $total }
security-phase-rekeying = Recifrando mensajes... { $done } / { $total }
security-phase-finalizing = Finalizando...
security-dont-close = No cierres la app durante este proceso

security-keys-ask = ¿Mostrar las claves privadas?
security-keys-title = Tus claves
security-keys-enter = Mostrar claves privadas
security-keys-lead-pin = Introduce tu PIN para mostrar tus claves.
security-keys-lead-password = Introduce tu contraseña para mostrar tus claves.
security-keys-transfer = Iniciar sesión en otro dispositivo
security-keys-transfer-hint = Para usar Vector en otro dispositivo, usa <b>{ $button }</b>. Es más rápido, y tus claves nunca salen de este dispositivo de una forma que otra persona pueda leer.
security-keys-warning = Muestra tus claves solo para guardarlas sin conexión o usarlas en otra app de Nostr. Cualquiera que las vea puede leer tus mensajes y actuar como tú.
security-keys-proceed = Mostrar claves de todos modos
security-keys-lead = Tus claves son tu cuenta. Cualquiera que las tenga puede leer tus mensajes y hablar como tú. <b>Anótalas sin conexión y nunca las compartas.</b>
security-keys-seed = Frase de recuperación
security-keys-nsec = Clave privada
security-keys-copy = Copiar
security-keys-reveal = Toca para mostrar
security-keys-done = Listo
security-keys-moving = ¿Cambias de dispositivo? Inicia sesión allí con un código
security-export-failed = Falló la exportación

security-migration-running = Ya hay una migración en curso
security-wait-for-change = Espera a que termine el cambio de cifrado
security-not-enabled = El cifrado local no está activado
security-already-enabled = El cifrado ya está activado
security-account-changed = La cuenta cambió, no se modificó nada
security-export-external = Esta es una cuenta con firmante externo. La clave de tu identidad está en tu app de firma, nunca en este dispositivo, así que no hay nada que exportar aquí.
security-export-account-changed = La cuenta cambió, así que no se exportó nada

security-rekey-starting = Iniciando...
security-rekey-keep-open = No cierres la app durante este proceso

security-biometric-offer-title = ¿Proteger con biometría?
security-biometric-offer-text = Desbloquea Vector con tu huella, tu rostro o el PIN del dispositivo. Sin PIN de Vector que recordar.<br><br>Elige Cancelar para configurar un PIN o una contraseña.
security-use-biometrics = Usar biometría
security-biometric-warning-title = Antes de continuar
security-biometric-warning-text = Vector quedará protegido por el bloqueo de pantalla de tu dispositivo: huella, rostro o PIN del dispositivo.<br><br><b>No quites el bloqueo de pantalla del teléfono sin desactivar antes el cifrado local en Vector</b>, o este dispositivo perderá el acceso a sus datos cifrados y tendrás que volver a iniciar sesión con tus claves.<br><br>Cambiar tu PIN o añadir huellas siempre es seguro.
security-biometric-rejected = El hardware biométrico rechazó la clave, inténtalo de nuevo
security-biometric-failed = No se pudo activar la biometría
security-switch-credential-title = Cambiar a PIN o contraseña
security-switch-credential-text = Elige la credencial que desbloqueará Vector a partir de ahora. ¡Si la olvidas, no hay forma de recuperarla!
security-switch-biometric-lead-pin = Introduce tu PIN actual para cambiar al desbloqueo biométrico.
security-switch-biometric-lead-password = Introduce tu contraseña actual para cambiar al desbloqueo biométrico.
security-now-biometric = Ahora se desbloquea con biometría
security-switch-failed = No se pudo cambiar
