# Changelog

Cambios de cada versión, pensados para quien usa el sistema. Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/); las versiones siguen [Semantic Versioning](https://semver.org/lang/es/).

La sección de cada versión se publica tal cual como notas de la Release en GitHub: sin ella, la versión no se despliega.

## [1.2.0] - 2026-12-21

### Agregado

- **Recordatorio por notificación a las 6 p. m.** De lunes a sábado, si a esa hora aún no se registró ningún consumo, llega una notificación al celular. Al tocarla se abre el Registro. Cada usuario lo activa desde el Registro con «Activar», y lo puede desactivar ahí mismo.

### Cambiado

- **Ícono de la app con fondo liso.** El escudo se ve igual, sobre un azul sin degradado. El celular le da la forma de sus otras apps. Si la app ya estaba instalada, el ícono nuevo puede tardar en aparecer.

## [1.1.1] - 2026-12-20

### Cambiado

- **Estudiantes y profesores ya no se pueden mezclar.** La base de datos rechaza a un profesor con grado y a un estudiante nuevo sin grado. Los registros que ya existían no cambian, y uno antiguo sin grado se puede seguir editando o desactivando.

### Corregido

- **La lista completa de estudiantes respeta el orden de los grados.** En secundaria, «4to» aparecía antes que «1ro» porque se ordenaba alfabéticamente por el nombre del grado.

## [1.1.0] - 2026-12-20

### Agregado

- **Deslizar hacia abajo para actualizar.** En la parte superior de cualquier pantalla, al arrastrar hacia abajo aparece un ícono que gira y la pantalla se actualiza en su lugar, sin quedar en blanco.
- **Recordatorio para registrar los consumos.** De lunes a sábado, mientras no haya ningún consumo registrado ese día, Inicio y Registro muestran un aviso. En Inicio trae el botón «Registrar ahora». Desaparece en cuanto se registra el primer consumo del día.
- **Vibración al tocar.** En Android, un toque corto confirma los botones + y −, el interruptor «Solo activos», el gesto de actualizar y cada guardado.

### Cambiado

- **Pantallas que cambian sin parpadeo.** Al tocar un enlace solo se reemplaza el contenido, con un fundido corto: ya no se recarga la página entera ni se ve la pantalla en blanco. La página se empieza a pedir apenas el dedo toca el enlace, y si tarda aparece una barra fina arriba. Atrás y Adelante vuelven a la misma posición de la pantalla.
- **Pestañas de grados al instante.** En la tabla semanal y en Cobranza, la pestaña tocada se marca de inmediato, la tira de grados no vuelve al inicio y el grado elegido siempre queda a la vista.
- **«Solo activos» y «Guardar» responden al toque.** El interruptor cambia en cuanto lo tocas, y el botón Guardar muestra un indicador mientras se guarda.

## [1.0.12] - 2026-12-14

### Agregado

- **Solo activos en Cobranza.** Un interruptor muestra únicamente a los estudiantes habilitados: la lista, el «Total por cobrar» y el conteo de «con deuda» dejan fuera a los dados de baja. Se combina con el filtro de grado.
- **Registrar pago desde el comprobante.** El botón lleva a los pagos de esa misma semana y estudiante.

### Cambiado

- **Comprobante con botones estilo iOS.** «Atrás», «Compartir» y «Copiar» usan íconos en lugar de emojis.
- **Transiciones suaves entre pantallas.** Al navegar, la página cambia con un fundido corto y la barra superior queda fija. Los navegadores sin soporte cargan la página como antes, y se desactiva si el dispositivo pide reducir el movimiento.

## [1.0.11] - 2026-12-11

### Corregido

- **Límite de intentos de inicio de sesión.** Al entrar correctamente solo se olvidan los intentos fallidos de ese usuario. Antes se borraban todos los de la red del colegio, así que alguien podía seguir probando claves de otra cuenta con solo entrar con la suya.

## [1.0.10] - 2026-12-10

### Agregado

- **Cambiar de semana desde el comprobante.** Las flechas ‹ › de arriba muestran el comprobante de la semana anterior o la siguiente sin volver a la tabla semanal. Conservan el grado y, si lo abriste desde **Cobranza**, «← Volver» sigue regresando ahí. No avanzan más allá de la semana actual, y no aparecen en la imagen que se comparte o se copia.

## [1.0.9] - 2026-12-10

### Agregado

- **Fiado a profesores.** Los profesores compran al fiado igual que los estudiantes. Se registran en **Estudiantes** eligiendo «Profesor» en lugar del grado; no puede haber dos profesores con el mismo nombre («Ya existe un profesor con ese nombre.»).
  - **Registro** tiene una tarjeta **Profesores** con la lista del día, el mismo editor de consumos y su propio «Resumen del día».
  - La tabla semanal de **Inicio** tiene una pestaña **Profesores**, desde donde se registran sus pagos y se ve su comprobante, que dice «Tipo: Profesor» en lugar del grado.
  - **Cobranza** los incluye y se puede filtrar por **Profesores**. El mensaje para compartir va dirigido al profesor.
  - **Cierre** muestra lo vendido a **Profesores** aparte de los sectores Menor y Mayor. La tarjeta «Alumnos atendidos» pasa a llamarse «Clientes atendidos».

### Cambiado

- **La base de datos se actualiza sola al publicar una versión.** Antes de actualizarla se guarda una copia completa en la carpeta de backups (`pre-migracion-NNN.db`). Si la actualización falla, la versión nueva no arranca y queda funcionando la anterior.

## [1.0.8] - 2026-12-09

### Corregido

- **Un estudiante dado de baja que todavía debe sigue en Cobranza.** Antes, al darlo de baja desaparecía de Cobranza y su deuda dejaba de sumar en «Total por cobrar», aunque seguía debiendo. Ahora sigue en la lista, marcado «Dado de baja», y su deuda cuenta en el total. Cuando termina de pagar, sale de la lista.
- **Consumos y abonos solo hasta hoy.** Se podía guardar un consumo o registrar un abono con fecha futura por un error al elegir la fecha; Cobranza ya los contaba, pero la semana y el comprobante no. Ahora una fecha posterior a hoy se rechaza con ««Fecha» no puede ser posterior a hoy.» y no se guarda nada.
- **No se repiten estudiantes ni productos.** Se podía registrar dos veces al mismo estudiante en el mismo grado, o tener dos productos activos con el mismo nombre, y el consumo podía terminar en la fila equivocada. Ahora se rechaza, sin importar mayúsculas ni espacios, con «Ya existe un estudiante con ese nombre en ese grado.» o «Ya existe un producto activo con ese nombre.». Un producto dado de baja no impide crear otro con su nombre, pero no se puede reactivar mientras haya uno activo que se llame igual.

### Seguridad

- **El límite de intentos de inicio de sesión ya no se puede esquivar.** Enviando muchos intentos a la vez desde la misma conexión se probaban más de 5 claves antes del bloqueo. Ahora los intentos de una misma conexión se procesan de a uno, así que nunca se prueban más de 5 claves cada 15 minutos. Los inicios de sesión correctos que llegan a la vez no se bloquean.

## [1.0.7] - 2026-12-09

### Cambiado

- **Los montos grandes separan los miles.** Los montos de mil o más se ven como «S/ 9,999.99» en lugar de «S/ 9999.99»: en todas las pantallas, en el comprobante, en los mensajes para compartir y en el total del editor de consumos mientras se cambian las cantidades. Al editar un producto, el campo de precio sigue mostrando el número sin comas para poder modificarlo.

### Corregido

- **Dos personas editando al mismo estudiante ya no se pisan.** Si dos cajeros abrían a la vez el consumo del mismo estudiante y el mismo día, el que guardaba último borraba lo que había registrado el otro. Ahora cada uno guarda solo lo que cambió en su pantalla: si uno sube la gelatina y el otro agrega un broaster, quedan las dos ventas.
- **Un consumo no se guarda dos veces si se corta la conexión.** Si la red fallaba justo después de guardar, el sistema reenviaba el formulario y la venta podía sumarse otra vez. Ahora cada formulario se guarda una sola vez: un reenvío muestra «Ese consumo ya estaba guardado: no se guardó de nuevo», y uno vencido o de antes de un reinicio no guarda nada y muestra «El formulario venció y el consumo no se guardó: vuelve a abrir al estudiante y regístralo».

## [1.0.5] - 2026-12-09

### Cambiado

- **Íconos con un mismo estilo en toda la aplicación.** Las flechas de navegación, la lupa del buscador, el recibo, el botón «Compartir», la marca de pago registrado y los íconos de «sin resultados», «sin consumos» y de error ahora tienen el mismo estilo que el resto de los íconos.

## [1.0.4] - 2026-12-09

### Corregido

- **Un formulario de pago viejo ya no registra el abono dos veces.** Si se volvía a enviar el mismo formulario más de una hora después, o después de reiniciar el sistema, el abono se guardaba otra vez. Ahora cada formulario vale hasta 24 horas y se recuerda durante todo ese tiempo; uno vencido o de antes de un reinicio no guarda nada y muestra «El formulario venció y el abono no se guardó: revisa los pagos y vuelve a registrarlo».
- **Corregir consumos de productos dados de baja.** Si un producto se daba de baja después de venderse, su consumo seguía sumando en la deuda pero desaparecía del editor, así que no había forma de corregirlo. Ahora el editor lo muestra en una sección «Histórico» con su precio de venta: se puede reducir o quitar, pero no aumentar, porque sería una venta nueva de un producto que ya no se vende.
- **El formulario de pago se ve completo en el celular.** En pantallas angostas el formulario aparecía corrido hacia la izquierda dentro de su tarjeta: no se veían las etiquetas «Monto» y «Fecha» y el botón «Registrar Abono» quedaba cortado. Ahora ocupa la tarjeta entera, igual que el formulario de nuevo producto.

### Seguridad

- **Los cambios de permisos rigen al instante.** Antes, si a un usuario se le quitaba el permiso de edición o se eliminaba su cuenta, seguía entrando con sus permisos anteriores hasta que vencía su sesión (hasta 24 horas). Ahora el sistema revisa el usuario en cada pantalla: un permiso quitado o dado se aplica en el siguiente clic, y un usuario eliminado vuelve al inicio de sesión.

## [1.0.3] - 2026-11-15

### Corregido

- **Semanas que cruzan de mes.** Una semana como la del 30 de noviembre al 5 de diciembre aparecía como «30-5/Diciembre/2026». Ahora muestra los dos meses, tanto en Pagos («Semana del 30 de Noviembre al 5 de Diciembre») como en el comprobante («30/Noviembre-5/Diciembre/2026»), y también los dos años cuando la semana cruza de año.
- **Saber qué día se está tocando en el celular.** En la tabla semanal, al bajar por la lista los días de las columnas quedaban fuera de la pantalla. Ahora cada celda muestra su día (por ejemplo «Mar 10/11») en el celular; en la computadora se sigue viendo solo el encabezado.
- **Nombres de productos partidos.** En la tabla semanal, nombres como «Salchipapa» o «Chicharrón» se cortaban a mitad de palabra («Salchipap / a»). Ahora cada celda muestra los productos en dos columnas y los nombres se leen enteros.
- **Pagar de más ya no deja montos negativos.** Si un estudiante abonaba más de lo que debía, el comprobante decía «Total a pagar: S/ -2.00» y la semana siguiente mostraba una deuda anterior negativa. Ahora el comprobante dice «Saldo a favor: S/ 2.00», la semana siguiente lo descuenta como «Saldo a favor anterior», y la tabla semanal y la página de pagos lo muestran como «S/ 2.00 a favor», en verde.

### Cambiado

- **Columnas de cuenta sin nada que cobrar, en gris azulado.** En la tabla semanal, Subtotal y Deuda anterior solo se resaltan en naranja cuando hay algo que cobrar, y Pagos solo en amarillo cuando hay deuda; si no, se ven en un gris azulado que se distingue de los días.

## [1.0.2] - 2026-11-15

### Corregido

- **Guardar consumos sin pasar por la lista del sector.** Si el editor de consumos se abría desde un enlace directo, al guardar el cajero era enviado a una pantalla que no puede ver y terminaba en el Registro sin el aviso «Consumo guardado». Ahora vuelve a la lista del sector del estudiante, con el aviso, y el botón para volver también lleva ahí.
- **Productos para usuarios sin permiso de edición.** Quien no puede editar veía el formulario para agregar productos y los botones «Editar» y «Desactivar», pero al usarlos no pasaba nada. Ahora solo ve el catálogo, a todo el ancho.

## [1.0.1] - 2026-11-15

### Corregido

- **Cierre de sesión desde otro sitio (seguridad).** Antes, un enlace o una imagen en cualquier página podía cerrar tu sesión sin que lo pidieras. Ahora la sesión solo se cierra con el botón de la app.
- **Cerrar sesión sacaba de la app.** Si cerrabas sesión justo después de entrar, el navegador volvía a la página anterior (por ejemplo, una pestaña en blanco) en lugar de mostrar el inicio de sesión.
- **Montos de S/ 0.00.** Un monto como `0.001` en un pago o en el precio de un producto se guardaba como S/ 0.00. Ahora se rechaza con el mensaje de monto inválido.

### Cambiado

- «Cerrar sesión» y «Salir» ahora son botones; se ven igual que antes.

## [1.0.0] - 2026-11-14

Primera versión en Rust: reemplaza a la aplicación en Go sobre la misma base de datos.

### Agregado

- Registro de consumos por sector y editor por estudiante, con resumen del día.
- Tabla semanal por grado con deuda anterior y pagos.
- Pagos sin duplicados por doble envío y comprobante semanal como imagen para compartir.
- Cobranza (estudiantes con deuda) y cierre del día.
- Altas, edición y baja de estudiantes y productos.
- Inicio de sesión con dos niveles de permiso y límite de intentos.
- Aplicación instalable en Android (PWA) y copia diaria automática de la base de datos.

[1.1.1]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.12...v1.1.0
[1.0.12]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.11...v1.0.12
[1.0.11]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.10...v1.0.11
[1.0.10]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.9...v1.0.10
[1.0.9]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.8...v1.0.9
[1.0.8]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.7...v1.0.8
[1.0.7]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.5...v1.0.7
[1.0.5]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.4...v1.0.5
[1.0.4]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.3...v1.0.4
[1.0.3]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/FernandoYZ/cnsv-kiosco/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/FernandoYZ/cnsv-kiosco/releases/tag/v1.0.0
