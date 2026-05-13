/*
Inserciones: [10, 20, 30, 5, 2, 25]

1. Insertar 10
Árbol balanceado.
[10]

2. Insertar 20
Árbol balanceado.
  10
    \
     20

3. Insertar 30
Árbol desbalanceado en el nodo 10 (Caso RR: Derecha-Derecha).
  10
    \
     20
       \
        30

-> Se aplica Rotación Simple a la Izquierda en el nodo 10.
    20
   /  \
 10    30

4. Insertar 5  
Árbol balanceado.
    20
   /  \
 10    30
 /
5

5. Insertar 2
Árbol desbalanceado en el nodo 10 (Caso LL: Izquierda-Izquierda).
    20
   /  \
 10    30
 /
5
/
2

-> Se aplica Rotación Simple a la Derecha en el nodo 10.
    20
   /  \
  5    30
 / \
2   10

6. Insertar 25
El 25 es mayor que 20 y menor que 30, se inserta a la izquierda del 30.
El árbol se mantiene BALANCEADO (Factor de balance de la raíz = 0). No requiere rotaciones.

    20
   /  \
  5    30
 / \   /
2  10 25

EXPLICACIÓN DE take()

.take() extrae el valor de un Option y deja None
en su lugar. Se utiliza para transferir ownership
de forma segura durante las rotaciones AVL.

Rust no permite mover datos directamente desde
una referencia mutable porque podría generar
errores de memoria o dobles liberaciones.

Con .take() se evita el error:
"cannot move out of borrowed content"


EXPLICACIÓN DE Box

Box<T> almacena datos en el heap y permite crear
estructuras recursivas como árboles AVL.

Sin Box, Rust no podría calcular el tamaño del Nodo
porque un Nodo contiene otros Nodos dentro de sí mismo.

Box también permite transferir ownership de manera segura.


*/

// Debug: Permite imprimir estructuras con {:?}
// Clone: Permite clonar libros cuando sea necesario.
#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,// ISBN es un número entero para simplificar
    titulo: String,//String es un tipo de dato texto para el titulo del libro
}

// Nodo del árbol AVL. Cada nodo tiene:
// - Un libro- Un hijo izquierdo
// - Un hijo derecho
// - Una altura para balancear el árbol 
struct Nodo {
    libro: Libro,// Cada nodo contiene un libro con su ISBN y título.

    // Hijo izquierdo del nodo.
    // Option indica que puede existir o no.
    // Box guarda el nodo en el heap.
    // Esto permite tener nodos recursivos sin problemas de tamaño.
    //box es un puntero inteligente que permite manejar memoria de forma segura.
    izquierdo: Option<Box<Nodo>>,

    // Hijo derecho del nodo
    // Option indica que puede existir o no.
    // Box guarda el nodo en el heap.
    //box es un puntero inteligente que permite manejar memoria de forma segura.
    //Esto permite tener nodos recursivos sin problemas de tamaño.
    derecho: Option<Box<Nodo>>,

    // Altura del nodo para balance AVL
    // 1 + máximo entre izquierda y derecha
    altura: i32,// La altura se utiliza para calcular el balance del nodo.
}
// Implementación de métodos para el nodo
impl Nodo {

    // Constructor para crear un nuevo nodo
    fn nuevo(libro: Libro) -> Self {// Recibe un libro y retorna un nodo con ese libro
        Nodo {
            libro,// El nodo contiene el libro recibido como argumento
            // Inicialmente no tiene hijos
            izquierdo: None,
            derecho: None,
            // Un nodo nuevo inicia con altura 1
            altura: 1,
        }
    }
}

// Obtiene la altura de un nodo.
// Si no existe retorna 0.
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {// Recibe una referencia a un nodo opcional y retorna su altura 
     nodo.as_ref().map_or(0, |n| n.altura)
    // as_ref(): significa que queremos una referencia al nodo dentro del Option, sin mover ownership.
    // Convierte &Option<Box<Nodo>>
    // en Option<&Box<Nodo>>
    // sin mover ownership.
    // map_or(): si el nodo es None, retorna 0. o si es Some(n), aplica la función |n| n.altura para obtener la altura del nodo.
    // Si es None -> retorna 0
    // Si es Some(n) -> retorna n.altura
   
}

// Recalcula la altura de un nodo basándose en sus hijos.
fn actualizar_altura(nodo: &mut Nodo) {
    // La altura es:
    // 1 + máximo entre izquierda y derecha
    nodo.altura = 1 + std::cmp::max(// Obtener altura del hijo izquierdo y derecho, tomar el máximo y sumar 1 para la altura del nodo actual
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );  
}
// Obtiene el factor de balance del AVL
fn obtener_balance(nodo: &Nodo) -> i32 {// El balance se calcula como la diferencia entre la altura del hijo izquierdo y la altura del hijo derecho.
    // Balance = altura izquierda - altura derecha
    obtener_altura(&nodo.izquierdo)
        - obtener_altura(&nodo.derecho)
}

// Rotación simple a la derecha
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {// Recibe un nodo y realiza una rotación a la derecha, retornando el nuevo nodo raíz después de la rotación.

    // take():
    // Extrae el hijo izquierdo del Option
    // dejando None en su lugar.
    // Esto transfiere ownership de forma segura.
    let mut x = y
        .izquierdo
        .take()
        .expect("Hijo izquierdo ausente");
    // El subárbol derecho de x
    // pasa a ser hijo izquierdo de y
    y.izquierdo = x.derecho.take();
    // Actualizar altura de y
    actualizar_altura(&mut y);
    // y se convierte en hijo derecho de x
    x.derecho = Some(y);
    // Actualizar altura de x
    actualizar_altura(&mut x);

    // Nueva raíz del subárbol
    x
}

// Rotación simple a la izquierda
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {// Recibe un nodo y realiza una rotación a la izquierda, retornando el nuevo nodo raíz después de la rotación.

    // Extrae el hijo derecho
    //take() mueve ownership del hijo derecho, dejando None en su lugar. Esto transfiere ownership de forma segura.
    let mut y = x
        .derecho
        .take()
        .expect("Hijo derecho ausente");

    // El subárbol izquierdo de y
    // pasa a ser hijo derecho de x
    x.derecho = y.izquierdo.take();

    // Actualizar altura de x
    actualizar_altura(&mut x);

    // x pasa a ser hijo izquierdo de y
    y.izquierdo = Some(x);

    // Actualizar altura de y
    actualizar_altura(&mut y);

    // Nueva raíz del subárbol
    y
}

// Inserta un libro en el árbol AVL
fn insertar(
    nodo_opt: Option<Box<Nodo>>,// Recibe un nodo opcional (puede ser None o Some(Box<Nodo>)) y un libro a insertar, retornando el nuevo nodo raíz después de la inserción y balanceo.
    libro: Libro,
) -> Box<Nodo> {// Retorna un nodo después de insertar el libro y balancear el árbol AVL.

    // Si el nodo no existe
    // crear uno nuevo
    let mut nodo = match nodo_opt {// Si el nodo es None, se crea un nuevo nodo con el libro. Si el nodo es Some(n), se utiliza ese nodo para continuar la inserción.
        None => return Box::new(Nodo::nuevo(libro)),// Si el nodo no existe, se crea un nuevo nodo con el libro y se retorna inmediatamente.
        Some(n) => n,
    };

    // Guardar ISBN a insertar
    let isbn_nuevo = libro.isbn;

    // Insertar en subárbol izquierdo
    if isbn_nuevo < nodo.libro.isbn {

        // take() mueve ownership del hijo
        nodo.izquierdo = Some(
            //take() mueve ownership del hijo izquierdo, dejando None en su lugar. Esto transfiere ownership de forma segura.
            insertar(nodo.izquierdo.take(), libro)
        );

    // Insertar en subárbol derecho
    } else if isbn_nuevo > nodo.libro.isbn {
        // take() mueve ownership del hijo derecho, dejando None en su lugar. Esto transfiere ownership de forma segura.
        nodo.derecho = Some(
            insertar(nodo.derecho.take(), libro)
        );

    } else {

        // ISBN duplicado
        // no insertar
        return nodo;
    }

    // Actualizar altura
    actualizar_altura(&mut nodo);

    // Obtener balance
    let balance = obtener_balance(&nodo);

    // ----------------------------
    // CASO LL (Izquierda-Izquierda)
    // ----------------------------
    if balance > 1
        && isbn_nuevo
            < nodo
                .izquierdo
                .as_ref()// as_ref() obtiene una referencia al nodo izquierdo sin mover ownership.
                .unwrap()// unwrap() obtine la referencia al nodo, asumiendo que existe 
                .libro
                .isbn
    {
        return rotar_derecha(nodo);
        // Si el balance es mayor que 1 y el ISBN nuevo es menor que el ISBN del hijo izquierdo, se realiza una rotación a la derecha en el nodo actual.
    }

    // ----------------------------
    // CASO RR (Derecha-Derecha)
    // ----------------------------
    if balance < -1
        && isbn_nuevo
            > nodo
                .derecho
                .as_ref()// as_ref() obtiene una referencia al nodo derecho sin mover ownership.
                .unwrap()// unwrap() obtiene el nodo dentro del Option, asumiendo que existe (ya que balance < -1 implica que el nodo derecho no es None).
                .libro
                .isbn
    {
        return rotar_izquierda(nodo);// Si el balance es menor que -1 y el ISBN nuevo es mayor que el ISBN del hijo derecho, se realiza una rotación a la izquierda en el nodo actual.
    }

    // ----------------------------
    // CASO LR (Izquierda-Derecha)
    // ----------------------------
    if balance > 1
        && isbn_nuevo
            > nodo
                .izquierdo
                .as_ref()// as_ref() obtiene una referencia al nodo izquierdo sin mover ownership.
                .unwrap()// unwrap() obtiene el nodo dentro del Option, asumiendo que existe (ya que balance > 1 implica que el nodo izquierdo no es None).
                .libro
                .isbn
    {

        // Rotación izquierda al hijo
        let hijo_izq =
            nodo.izquierdo.take().unwrap();
            // take() mueve ownership del hijo izquierdo, dejando None en su lugar. Esto transfiere ownership de forma segura.

        nodo.izquierdo =
            Some(rotar_izquierda(hijo_izq));

        // Luego rotación derecha al padre
        return rotar_derecha(nodo);
    }

    // ----------------------------
    // CASO RL (Derecha-Izquierda)
    // ----------------------------
    if balance < -1
        && isbn_nuevo
            < nodo
                .derecho
                .as_ref()// as_ref() obtiene una referencia al nodo derecho sin mover ownership.
                .unwrap()// unwrap() obtiene el nodo dentro del Option, asumiendo que existe (ya que balance < -1 implica que el nodo derecho no es None).
                .libro
                .isbn
    {

        // Rotación derecha al hijo derecho
        let hijo_der =
            nodo.derecho.take().unwrap();
        // Rotación derecha al hijo derecho, moviendo ownership del hijo derecho y dejando None
        nodo.derecho =
            Some(rotar_derecha(hijo_der));

        // Luego rotación izquierda al padre
        return rotar_izquierda(nodo);
    }

    // Retornar nodo balanceado
    nodo
}

// Busca un libro por ISBN en el árbol AVL.
// Retorna una referencia al libro si existe.
fn buscar(
    nodo: &Option<Box<Nodo>>,
    isbn: u32,
) -> Option<&Libro> {

    match nodo {

        // Si el nodo no existe
        None => None,

        // Si el nodo existe
        Some(n) => {

            // ISBN encontrado
            if isbn == n.libro.isbn {

                Some(&n.libro)

            // Buscar en el subárbol izquierdo
            } else if isbn < n.libro.isbn {

                buscar(&n.izquierdo, isbn)

            // Buscar en el subárbol derecho
            } else {

                buscar(&n.derecho, isbn)
            }
        }
    }
}

// Imprime el árbol visualmente
fn imprimir(
    nodo: &Option<Box<Nodo>>,// Recibe una referencia a un nodo opcional y un nivel para imprimir el árbol de forma visual, mostrando la estructura del árbol con indentación.
    nivel: usize,// El nivel se utiliza para determinar la cantidad de indentación al imprimir cada nodo, ayudando a visualizar la estructura del árbol.
) {

    // Si el nodo existe
    if let Some(n) = nodo {

        // Imprimir subárbol derecho
        imprimir(&n.derecho, nivel + 1);

        // Imprimir nodo actual
        println!(
            "{:indent$}[ISBN: {}] {}",// Imprime el nodo actual con indentación basada en el nivel, mostrando el ISBN y el título del libro.
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 4
        );

        // Imprimir subárbol izquierdo
        imprimir(&n.izquierdo, nivel + 1);
    }
}


// Extrae el libro mínimo de un subárbol y devuelve el subárbol remanente rebalanceado.
// Esto asegura que cada nodo recorrido en la búsqueda del sucesor vuelva a verificar su balance.
fn extraer_minimo(mut nodo: Box<Nodo>) -> (Libro, Option<Box<Nodo>>) {
    if nodo.izquierdo.is_none() {
        (nodo.libro, nodo.derecho)
    } else {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        let (libro_min, nuevo_subarbol) = extraer_minimo(hijo_izq);
        nodo.izquierdo = nuevo_subarbol;
        
        // Rebalancear el camino de regreso
        actualizar_altura(&mut nodo);
        let mut nodo_opt = Some(nodo);
        let balance = obtener_balance(nodo_opt.as_ref().unwrap());
        
        // Aplicar rotaciones si el camino hacia el mínimo se desbalanceó
        if balance < -1 {
            let n = nodo_opt.take().unwrap();
            if obtener_balance(n.derecho.as_ref().unwrap()) > 0 {
                let mut padre = n;
                let hijo = padre.derecho.take().unwrap();
                padre.derecho = Some(rotar_derecha(hijo));
                nodo_opt = Some(rotar_izquierda(padre));
            } else {
                nodo_opt = Some(rotar_izquierda(n));
            }
        } else if let Some(ref mut n) = nodo_opt {
            actualizar_altura(n);
        }
        
        (libro_min, nodo_opt)
    }
}

// Elimina un libro por ISBN y mantiene el balance AVL de forma estricta
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None, // Manejo de caso borde: el nodo o árbol vacío
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        // Caso 1 y 2: Hoja o un solo hijo
        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo;
        }

        // Caso 3: Dos hijos (Usa el extractor con rebalanceo interno)
        let hijo_der = nodo.derecho.take().unwrap();
        let (libro_sucesor, nuevo_derecho) = extraer_minimo(hijo_der);
        nodo.libro = libro_sucesor;
        nodo.derecho = nuevo_derecho;
    }

    // Rebalanceo del nodo actual tras la eliminación
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso LL
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return Some(rotar_derecha(nodo));
    }

    // Caso LR
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return Some(rotar_derecha(nodo));
    }

    // Caso RR
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return Some(rotar_izquierda(nodo));
    }

    // Caso RL
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

// Cuenta el total de nodos del árbol
fn contar_nodos(
    nodo: &Option<Box<Nodo>>
) -> usize {

    match nodo {

        None => 0,

        Some(n) => {
            1
            + contar_nodos(&n.izquierdo)
            + contar_nodos(&n.derecho)
        }
    }
}

// Busca el libro con ISBN más alto
fn mayor_isbn(
    nodo: &Option<Box<Nodo>>
) -> Option<&Libro> {

    match nodo {

        None => None,

        Some(n) => {

            // El ISBN mayor siempre
            // está más a la derecha
            if n.derecho.is_none() {

                Some(&n.libro)

            } else {

                mayor_isbn(&n.derecho)
            }
        }
    }
}

fn main() {

    // Raíz inicial vacía
    let mut raiz: Option<Box<Nodo>> = None;

    // Datos de prueba
    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!(
        "--- Sistema de Inventario de Librería (AVL) ---"
    );

    // Insertar datos al árbol
    for (isbn, titulo) in datos {

        let libro = Libro {
            isbn,
            titulo: titulo.to_string(),
        };

        // Insertar en AVL
        raiz = Some(insertar(
            raiz.take(),
            libro,
        ));
    }

    // Mostrar árbol final
    imprimir(&raiz, 0);

    // --- ESPACIO PARA PRUEBAS ---
    println!("\n--- PRUEBAS DE BÚSQUEDA ---");

// Buscar libro existente
match buscar(&raiz, 25) {

    Some(libro) => {
        println!(
            "Libro encontrado: {} - {}",
            libro.isbn,
            libro.titulo
        );
    }

    None => {
        println!("Libro no encontrado");
    }
}

// Buscar libro inexistente
match buscar(&raiz, 100) {

    Some(libro) => {
        println!(
            "Libro encontrado: {} - {}",
            libro.isbn,
            libro.titulo
        );
    }

    None => {
        println!("Libro con ISBN 100 no existe");
    }
}

    println!("\n--- ELIMINACIÓN AVL ---");


    // Caso Borde: Intentar eliminar algo que no existe
    println!("Intentando eliminar un ISBN inexistente (99):");
    raiz = eliminar(raiz.take(), 99); // No debe mutar nada ni romper el programa

    // Eliminar nodo hoja real
    println!("\nEliminando un nodo hoja (ISBN 2):");
    raiz = eliminar(raiz.take(), 2);
    imprimir(&raiz, 0);

    // Eliminar nodo con un hijo real (Tras quitar el 2, el 5 queda con un solo hijo que es el 10)
    println!("\nEliminando un nodo con un hijo (ISBN 5):");
    raiz = eliminar(raiz.take(), 5);
    imprimir(&raiz, 0);

    // Eliminar la raíz (ISBN 20)
    println!("\nEliminando la raíz del árbol (ISBN 20):");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);
println!("\n--- ESTADÍSTICAS DEL ÁRBOL ---");

// Altura total
println!(
    "Altura del árbol: {}",
    obtener_altura(&raiz)
);

// Total de nodos
println!(
    "Total de nodos: {}",
    contar_nodos(&raiz)
);

// ISBN más alto
match mayor_isbn(&raiz) {

    Some(libro) => {
        println!(
            "ISBN más alto: {} - {}",
            libro.isbn,
            libro.titulo
        );
    }

    None => {
        println!("El árbol está vacío");
    }
}

println!("\n--- PRUEBA ÁRBOL VACÍO ---");

raiz = eliminar(raiz.take(), 10);
raiz = eliminar(raiz.take(), 25);
raiz = eliminar(raiz.take(), 30);

imprimir(&raiz, 0);

match buscar(&raiz, 10) {
    Some(_) => println!("Error"),
    None => println!("El árbol está vacío"),
}

}