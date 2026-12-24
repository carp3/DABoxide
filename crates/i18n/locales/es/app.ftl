# Navigation
nav-radio = Radio
nav-stations = Emisoras
nav-signal = Señal
nav-settings = Ajustes

# Player
recent-stations = Recientes
your-stations = Tus emisoras
your-stations-empty = Toca el corazón de una emisora para guardarla aquí.
play = Reproducir
stop = Detener
previous-station = Emisora anterior
next-station = Emisora siguiente
favourite-add = Añadir a tus emisoras
favourite-remove = Quitar de tus emisoras
volume = Volumen
mute = Silenciar
unmute = Activar sonido
channel = Canal
frequency = Frecuencia
bitrate = Tasa de bits
format = Formato
connecting = Conectando…
no-signal = Sin señal
in-browser = Reproduciendo en un navegador web
in-browser-text = Pulsa Reproducir para escuchar aquí.
no-station = Elige una emisora para escuchar
station-artwork = Imagen enviada por { $station }
picture-choose = Elegir imagen…
picture-remove = Quitar imagen

# Finding stations
scan-start = Buscar emisoras
scan-again = Buscar de nuevo
scan-cancel = Cancelar
scan-channel = Buscando en el canal { $channel }…
scan-found = { $count ->
    [one] { $count } emisora encontrada
   *[other] { $count } emisoras encontradas
}
station-count = { $count ->
    [one] { $count } emisora
   *[other] { $count } emisoras
}
search-stations = Buscar emisoras
search-empty = Ninguna emisora coincide con tu búsqueda.
welcome-title = Te damos la bienvenida a DABoxide
welcome-text = Conecta tu receptor USB RTL-SDR y su antena, y deja que DABoxide encuentre las emisoras de tu zona. Tarda uno o dos minutos.

# Reception
signal-good = Buena recepción
signal-good-text = Todo llega con claridad.
signal-fair = Recepción aceptable
signal-fair-text = Puede haber cortes breves. Mover un poco la antena puede ayudar.
signal-poor = Mala recepción
signal-poor-text = Coloca la antena en vertical cerca de una ventana, lejos del ordenador y de otros aparatos electrónicos.
signal-none = Sin recepción
signal-idle-text = Reproduce una emisora para ver cómo llega. Después mueve la antena y observa el indicador.
signal-snr = Relación señal/ruido
signal-intact = Sonido recibido intacto
signal-level = Nivel de entrada
signal-gain = Ganancia del sintonizador
signal-offset = Desviación de frecuencia
signal-tuner = Sintonizador
signal-multiplex = Múltiplex
signal-protection = Protección contra errores

# Receiver
receiver = Receptor
receiver-connected = RTL-SDR conectado
receiver-disconnected = Ningún receptor conectado

# Settings
automatic = Automático
settings-general = General
language = Idioma
appearance = Apariencia
appearance-light = Claro
appearance-dark = Oscuro
keep-playing = Seguir reproduciendo al cerrar la ventana
online-logos = Buscar en línea los logotipos que faltan
online-logos-text = Usa RadioDNS, el directorio de las propias emisoras. Todo lo demás funciona sin Internet.
receiver-network = Receptor de red
receiver-address = Dirección
receiver-address-hint = La dirección de un servidor rtl_tcp, por ejemplo 192.168.1.20:1234

# Web server
web-server = Servidor web
web-text = Escucha y controla la radio en un navegador web.
web-port = Puerto
web-access = Disponible en
web-access-local = Solo este ordenador
web-access-network = Red doméstica
web-password = Contraseña
web-password-hint = Opcional
web-open = Abrir página web
web-running = Activo en { $address }
web-port-busy = Otro programa está usando el puerto { $port }. Elige otro.
web-port-reserved = El puerto { $port } necesita permisos de administrador. Elige uno entre 1024 y 65535.
web-failed = No se pudo iniciar el servidor web.
web-open-warning = Sin contraseña, cualquiera en tu red puede controlar la radio.

# Web page
web-sign-in = Iniciar sesión
web-wrong-password = La contraseña no es correcta.
web-on-computer = Reproduciendo en el ordenador. Pulsa Reproducir para escuchar aquí.
web-elsewhere = Reproduciendo en otro navegador. Pulsa Reproducir para escuchar también aquí.
web-disconnected = Se perdió la conexión con DABoxide. Reintentando…

# About
about = Acerca de
about-text = Radio digital para tu ordenador
about-author = por { $name }
about-version = Versión { $version }
about-licence = Gratuito y de código abierto, con la licencia Mozilla Public License 2.0
about-source = Código fuente
about-report = Informar de un problema
about-licences = Licencias de código abierto

# Menus and tray
menu-main = Menú principal
menu-about = Acerca de DABoxide
menu-settings = Ajustes…
menu-show = Mostrar DABoxide
menu-hide = Ocultar DABoxide
menu-hide-others = Ocultar otros
menu-show-all = Mostrar todo
menu-quit = Salir de DABoxide
menu-edit = Edición
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Pegar
menu-select-all = Seleccionar todo
menu-playback = Reproducción
menu-window = Ventana
menu-close = Cerrar
menu-minimise = Minimizar
background-title = DABoxide sigue abierto
background-menu-bar = Haz clic en su icono de la barra de menús para volver a abrirlo.
background-taskbar = Haz clic en su icono en la esquina de la barra de tareas para volver a abrirlo.
background-desktop = Vuelve a abrirlo desde tus aplicaciones.

# Problems
retry = Reintentar
problem-no-receiver = No se encontró ningún receptor USB
problem-no-receiver-text = Conecta un receptor USB RTL-SDR a este ordenador. DABoxide continuará solo.
problem-receiver-busy = El receptor USB está en uso
problem-receiver-busy-text = Cierra otros programas de radio y vuelve a intentarlo.
problem-permission = El receptor USB necesita permiso
problem-permission-text = Linux aún no te permite usar este receptor. DABoxide puede configurarlo una sola vez. Después, desconecta el receptor y vuelve a conectarlo.
problem-permission-action = Permitir acceso
problem-permission-failed = No se pudo configurar el acceso
problem-permission-failed-text = Introduce estos comandos en un terminal y vuelve a conectar el receptor.
problem-driver-missing = El receptor USB necesita un controlador
problem-driver-missing-text = Windows ya incluye uno adecuado. DABoxide puede instalarlo para este receptor. Windows te pedirá permiso antes.
problem-driver-missing-action = Instalar controlador
problem-unknown-tuner = Este receptor USB no es compatible
problem-unknown-tuner-text = DABoxide no reconoce el chip sintonizador de este receptor.
problem-receiver-lost = Se desconectó el receptor USB
problem-receiver-lost-text = Vuelve a conectarlo. DABoxide continuará solo.
problem-network-receiver = El receptor de red no responde
problem-network-receiver-text = Comprueba que esté en marcha y que su dirección en los ajustes sea correcta.
problem-installation = DABoxide no está instalado por completo
problem-installation-text = Falta una parte que se comunica con el receptor USB. Vuelve a instalar DABoxide.
problem-audio-output = No hay salida de sonido
problem-audio-output-text = Conecta altavoces o auriculares, o revisa los ajustes de sonido de este ordenador.
problem-nothing-found = No se encontraron emisoras
problem-nothing-found-text = Comprueba que la antena esté conectada, colócala en vertical cerca de una ventana y busca de nuevo.
problem-no-signal = Ahora mismo no se puede recibir esta emisora
problem-no-signal-text = Prueba a mover la antena. DABoxide continuará cuando vuelva la señal.

# Driver guide (Windows)
driver-failed = No se pudo instalar el controlador automáticamente
driver-step-download = Descarga Zadig desde su sitio web y ábrelo.
driver-step-list = En Zadig, elige «Options» y después «List All Devices».
driver-step-choose = Elige «Bulk-In, Interface (Interface 0)» en la lista. Algunos receptores aparecen como «RTL2832U».
driver-step-install = Comprueba que a la derecha ponga WinUSB y elige «Replace Driver» o «Install Driver».
driver-open = Abrir el sitio web de Zadig

# Command line
cli-no-stations = Todavía no hay emisoras. Búscalas primero con: daboxide-cli scan
cli-unknown-station = No hay ninguna emisora llamada «{ $name }».
cli-stop-hint = Pulsa Ctrl+C para detener.
