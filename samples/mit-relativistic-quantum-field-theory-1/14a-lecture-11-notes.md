<!-- pdf2md:added -->
[← Lecture 10 Notes](13a-lecture-10-notes.md) · [Contents](00-contents.md) · [Lecture 11: transcript](14-lecture-11-computation-of-correlation-functions-in-perturbation-theory-and-feynman-diagrams.md) · [Lecture 12 Notes →](15a-lecture-12-notes.md)

---

# Lecture 11 Notes

<sup>Lecture 11 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=pWHUGzxzPNk), the text between them is rewritten from the [transcript](14-lecture-11-computation-of-correlation-functions-in-perturbation-theory-and-feynman-diagrams.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-11-mar-13-2023"></a>Lecture 11 (Mar. 13, 2023)

_Computation of correlation functions in perturbation theory: the correlation functions of an interacting theory in terms of those of the free theory, expansion in the coupling constant, diagrammatic representation (Feynman diagrams), combinatorial and symmetry factors, Feynman rules in coordinate and momentum space, examples in both._

<a id="s-11-1"></a>

## 11.1 Recap: The Master Formula

<sup>[▶ 0:10](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=10s)</sup>

We first recall the master formula that we derived for the path integral. Let $`X`$ be some product of operators. Then its time-ordered expectation value in the vacuum $`| \Omega \rangle`$ can be written as

<a id="eq-11.1"></a>

```math
\langle \Omega | T ( X ) | \Omega \rangle = \frac{\int D \phi \; X \, e^{i S}}{\int D \phi \; e^{i S}} . \qquad \text{(11.1)}
```

On the right-hand side $`X`$ simply goes into the integrand. This formula applies, in principle, to any theory and to any $`X`$. The things inside $`X`$ should always be understood as time ordered; $`T`$ means time ordering.

<a id="s-11-2"></a>

## 11.2 An Interacting Theory in Terms of the Free Theory

<sup>[▶ 1:17](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=77s)</sup>

We now apply [(11.1)](#eq-11.1) to an interacting theory. We write the action as the action of the free theory plus the interaction part,

<a id="eq-11.2"></a>

```math
S = S_{0} + S_{I} , \qquad S_{I} = \int d^{4} x \, \mathcal{L}_{I} = - \int dt \, H_{I} . \qquad \text{(11.2)}
```

The interaction part is the integral of the interaction part of the Lagrangian density, and it is also minus the interaction part of the Hamiltonian integrated over time. The reason for this simple relation is that we assume that the interaction does not contain time derivatives. It is then essentially a potential term in the Lagrangian density, and in the Hamiltonian it differs just by a minus sign.

We cannot solve the interacting theory exactly. Our goal is to treat $`S_{I}`$ as small compared with $`S_{0}`$ and to expand in $`S_{I}`$. An example of $`S_{I}`$ is the $`\lambda \phi^{4}`$ interaction that we wrote down before. For this purpose we write [(11.1)](#eq-11.1) more explicitly:

<a id="eq-11.3"></a>

```math
\langle \Omega | T ( X ) | \Omega \rangle = \frac{\int D \phi \; X \, e^{i S_{0}} \, e^{i S_{I}}}{\int D \phi \; e^{i S_{0}} \, e^{i S_{I}}} = \frac{\langle 0 | T \left( X e^{i S_{I}} \right) | 0 \rangle_{0}}{\langle 0 | T \left( e^{i S_{I}} \right) | 0 \rangle_{0}} . \qquad \text{(11.3)}
```

We call this equation $`( * )`$. In the first step, both integrals are now path integrals of the free theory, with weight $`e^{i S_{0}}`$: upstairs we can treat $`X e^{i S_{I}}`$ as just another insertion, some $`X'`$, in the free theory, and similarly downstairs. In the second step we interpret the numerator and the denominator as correlation functions in the free theory. Here $`| 0 \rangle`$ is the vacuum of the free theory, and the subscript $`0`$ means "in the free theory". To write the numerator as an expectation value in the free theory we should divide it by the path integral with just $`e^{i S_{0}}`$, and the same for the denominator. Since upstairs and downstairs are divided by the same path integral, it cancels, and we can directly write the ratio of the two correlation functions.

This is a very nice form:

- $`( * )`$ is an **exact expression, which writes correlation functions of an interacting theory in terms of those of the free theory**. Both the numerator and the denominator are correlation functions in the free theory, and can in principle be evaluated as we discussed before.
- $`( * )`$ is precisely equation (4.31) of Peskin and Schroeder, who derive it using the interaction picture. With the path integral the derivation is trivial: one just splits the exponential of the full theory into that of the free theory and the interacting part. Once one has understood how the path integral works, the equation follows automatically.
- $`( * )`$ is general. Later we will be able to apply the same expression when we include fermions, photons, and so on.

From the questions: what is there to time-order in $`e^{i S_{I}}`$? As discussed before, whenever a time-ordered exponential appears, one should expand the exponential in a power series. Each term is then a bunch of factors, and one time-orders them.

<a id="s-11-3"></a>

## 11.3 Expansion in Powers of the Interaction

<sup>[▶ 8:50](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=530s)</sup>

We now evaluate $`( * )`$ using perturbation theory: we treat $`S_{I}`$ as small and expand $`( * )`$ in a power series of $`S_{I}`$. Let $`G_{n}`$ be an $`n`$-point function of the full theory, [(11.3)](#eq-11.3) with $`X`$ a product of $`n`$ fields. When we expand, each power of $`i S_{I}`$ becomes $`- i \int dt \, H_{I}`$, so that

<a id="eq-11.4"></a>

```math
G_{n} = \frac{\langle 0 | T X | 0 \rangle - i \int dt \, \langle 0 | T ( X H_{I} ) | 0 \rangle + \cdots}{1 - i \int dt \, \langle 0 | T ( H_{I} ) | 0 \rangle + \cdots} . \qquad \text{(11.4)}
```

Remember that $`X`$ and $`H_{I}`$ have to be time-ordered together, because both are in the same integrand. We always assume that the interacting part is small, so we can also expand the denominator. This is just a Taylor expansion:

<a id="eq-11.5"></a>

```math
G_{n} = G_{n}^{( 0 )} + i \, \langle 0 | T X | 0 \rangle \int dt \, \langle 0 | T H_{I} | 0 \rangle - i \int dt \, \langle 0 | T ( X H_{I} ) | 0 \rangle + \cdots . \qquad \text{(11.5)}
```

The zeroth order, $`G_{n}^{( 0 )} = \langle 0 | T X | 0 \rangle`$, is the $`n`$-point function of the free theory; the superscript $`( 0 )`$ denotes a correlation function of the free theory. The second term comes from bringing the first-order term of the denominator up and multiplying it with the zeroth-order term of the numerator. Together with the third term, these are the full first-order terms: the first correction to the free $`n`$-point function. The dots are the higher-order perturbations.

All these correlation functions of the free theory can be evaluated with the Wick theorem, used over and over. This is not difficult now, but in practice it is still pretty tedious, so it is worth making an effort to simplify the process. The technique that simplifies it is called Feynman diagrams.

<a id="s-11-4"></a>

## 11.4 Feynman Diagrams

<sup>[▶ 14:05](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=845s)</sup>

So far the equations apply to any theory and any kind of interaction. We now work with a specific case,

<a id="eq-11.6"></a>

```math
\mathcal{L}_{I} = - \frac{\lambda}{4 !} \, \phi^{4} , \qquad \lambda \ll 1 . \qquad \text{(11.6)}
```

Then $`H_{I} = \frac{\lambda}{4 !} \int d^{3} \vec{x} \, \phi^{4}`$. We assume that $`\lambda`$ is small, so that we can expand in $`\lambda`$.

**11.4.1 The Two-Point Function to First Order**

<sup>[▶ 14:45](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=885s)</sup>

We consider the simplest correlation function, the two-point function $`G_{2}`$. The two-point function is the Feynman function, but now the Feynman function $`G_{F}`$ of the interacting theory. By translation symmetry it is a function of $`x_{1} - x_{2}`$ only; this does not depend on whether the theory is free or interacting. We calculate it to the next order by inserting into [(11.5)](#eq-11.5). There $`H_{I}`$ is an integral over the three spatial dimensions, which combines with $`\int dt`$ into an integral over four-dimensional spacetime:

<a id="eq-11.7"></a>

```math
\begin{aligned} G_{F} ( x_{1} - x_{2} ) &= \langle \Omega | T \phi ( x_{1} ) \phi ( x_{2} ) | \Omega \rangle \\ &= G_{F}^{( 0 )} ( x_{1} - x_{2} ) + i \frac{\lambda}{4 !} \, G_{F}^{( 0 )} ( x_{1} - x_{2} ) \times \int d^{4} x \, \langle 0 | T \phi^{4} ( x ) | 0 \rangle \\ & \quad - \frac{i \lambda}{4 !} \int d^{4} x \, \langle 0 | T \left( \phi ( x_{1} ) \phi ( x_{2} ) \phi^{4} ( x ) \right) | 0 \rangle + \mathcal{O} ( \lambda^{2} ) . \end{aligned} \qquad \text{(11.7)}
```

The zeroth order is the two-point function of the free theory, $`G_{F}^{( 0 )}`$. In the last term, $`\phi ( x_{1} )`$, $`\phi ( x_{2} )`$ and $`\phi^{4} ( x )`$ are all time-ordered together, and $`x`$ is integrated over.

**Note.** Although we have written down only the first-order terms, one can continue. All terms in the expansion

1. can be evaluated by repeatedly applying the Wick theorem. Any such function factorizes into two-point functions, and the two-point functions are just the free ones, $`G_{F}^{( 0 )}`$;
2. so the final results always have the form of a sum over products of $`G_{F}^{( 0 )}`$'s, plus possible integrations.

The general structure is therefore pretty simple. As an example we evaluate the two first-order pieces of [(11.7)](#eq-11.7). We write $`x_{12}`$ for $`x_{1} - x_{2}`$ to save a little effort.

In the second term of [(11.7)](#eq-11.7), all four $`\phi`$'s are at the same point and can only be contracted among themselves. This gives two Feynman propagators, each at zero separation, $`G_{F}^{( 0 )} ( x - x ) = G_{F}^{( 0 )} ( 0 )`$. There are three different ways to group four $`\phi`$'s into two pairs, hence a factor of $`3`$.

In the third term we have to contract six $`\phi`$'s: $`\phi ( x_{1} )`$, $`\phi ( x_{2} )`$ and the four $`\phi ( x )`$. There are two possible patterns. Either $`\phi ( x_{1} )`$ and $`\phi ( x_{2} )`$ contract with each other, and the four $`\phi ( x )`$ contract among themselves as before, again with a factor of $`3`$. Or $`\phi ( x_{1} )`$ contracts with one of the $`\phi ( x )`$, and then $`\phi ( x_{2} )`$ also has to contract with one of them: there are four possibilities for $`\phi ( x_{1} )`$ and then three for $`\phi ( x_{2} )`$, a combinatorial factor of $`4 \cdot 3`$, and the last two $`\phi ( x )`$ contract with each other. Altogether

<a id="eq-11.8"></a>

```math
\begin{aligned} G_{F} ( x_{1} - x_{2} ) &= G_{F}^{( 0 )} ( x_{12} ) \\ & \quad + \frac{i \lambda}{4 !} \, G_{F}^{( 0 )} ( x_{12} ) \cdot 3 \int d^{4} x \; G_{F}^{( 0 )} ( 0 ) \, G_{F}^{( 0 )} ( x - x ) \\ & \quad - \frac{i \lambda}{4 !} \, G_{F}^{( 0 )} ( x_{12} ) \, 3 \int d^{4} x \left( G_{F}^{( 0 )} ( 0 ) \right)^{2} \\ & \quad - \frac{i \lambda}{4 !} \, 4 \cdot 3 \int d^{4} x \; G_{F}^{( 0 )} ( x_{1} - x ) \, G_{F}^{( 0 )} ( x_{2} - x ) \cdot G_{F}^{( 0 )} ( 0 ) + \mathcal{O} ( \lambda^{2} ) . \end{aligned} \qquad \text{(11.8)}
```

The second and the third line are identical up to the sign, so they cancel. We are left with

<a id="eq-11.9"></a>

```math
G_{F} ( x_{1} - x_{2} ) = G_{F}^{( 0 )} ( x_{12} ) - \frac{i \lambda}{2} \int d^{4} x \; G_{F}^{( 0 )} ( x_{1} - x ) \, G_{F}^{( 0 )} ( x_{2} - x ) \, G_{F}^{( 0 )} ( 0 ) + \mathcal{O} ( \lambda^{2} ) . \qquad \text{(11.9)}
```

**11.4.2 Diagrammatic Representation**

<sup>[▶ 26:20](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=1580s)</sup>

This procedure can be represented diagrammatically. We introduce a single line between two points $`x`$ and $`y`$ for $`G_{F}^{( 0 )} ( x - y )`$. Then [(11.8)](#eq-11.8) reads as in Figure 11.1.

![Figure 11.1](images/notes-lec11-fig1.svg)

_Figure 11.1: The two-point function to first order as diagrams. The two terms with the factor 1/8 cancel and are struck out (board at ▶ 29:05)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 29:05](images/notes-lec11-fig1.png)

</details>

The first term is a line from $`x_{1}`$ to $`x_{2}`$. In the second term, $`3 / 4 ! = 1 / 8`$, so it is $`+ \frac{i \lambda}{8}`$ times the line from $`x_{1}`$ to $`x_{2}`$ times the four $`\phi ( x )`$ contracted with themselves: two propagators that both begin and end at $`x`$, drawn as a figure eight with the point $`x`$ in the middle. The third term is identical, with $`- \frac{i \lambda}{8}`$. In the last term, $`12 / 24 = 1 / 2`$: it is $`- \frac{i \lambda}{2}`$ times a line from $`x_{1}`$ to $`x`$, a line from $`x`$ to $`x_{2}`$, and a line from $`x`$ to itself, a loop attached at $`x`$. The two terms with the figure eight cancel, and the first and the last term remain.

We see that each factor of $`H_{I}`$ (or of $`S_{I}`$) that we bring down corresponds to a point $`x`$ with four legs, one for each $`\phi ( x )`$. We call this an **interaction vertex**.

**In practice it is much easier to draw the diagrams first, and then to write down the expressions from the diagrams**, because the diagrams are much more intuitive. What is happening in any of these terms is that we find all possible ways to contract the fields, and this is much easier to do by drawing than by counting. So we just draw all possible diagrams; these diagrams are called **Feynman diagrams**. The rules that convert a diagram into an analytic expression are called the **Feynman rules**.

**11.4.3 An Example at Order $`\lambda^{2}`$**

<sup>[▶ 31:45](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=1905s)</sup>

At order $`\lambda^{2}`$ there are many terms: with $`H_{I}`$ squared upstairs, with contributions from downstairs, and so on. We look at just one of them, the term of the numerator with $`X`$ and two powers of $`H_{I}`$:

<a id="eq-11.10"></a>

```math
\frac{1}{2 !} \left( \frac{- i \lambda}{4 !} \right)^{2} \int d^{4} x \, d^{4} y \; \langle 0 | T \phi ( x_{1} ) \phi ( x_{2} ) \phi^{4} ( x ) \phi^{4} ( y ) | 0 \rangle . \qquad \text{(11.10)}
```

The $`\frac{1}{2 !}`$ comes from expanding the exponential to second order, and the coefficient is squared for the same reason. Later we will not even need to write down such a term; we will immediately write down all the diagrams. Here, to understand the process, we find all possible contractions of this particular term by drawing. There are the two external points $`x_{1}`$ and $`x_{2}`$, each with one leg, and the two vertices $`x`$ and $`y`$, each with four legs, and we have to find all possible ways to connect them. The inequivalent ways are shown in Figures 11.2 and 11.3. We give each a label for later use:

- **(a)** $`x_{1}`$ and $`x_{2}`$ both connect to $`x`$; the two remaining legs of $`x`$ connect to $`y`$; the two remaining legs of $`y`$ connect to each other.
- **(b)** $`x_{1}`$ connects to $`x`$ and $`x_{2}`$ connects to $`y`$; the three remaining legs of $`x`$ connect to the three remaining legs of $`y`$.
- **(b′)** $`x_{1}`$ connects to $`x`$, $`x`$ to $`y`$, and $`y`$ to $`x_{2}`$, with one loop at $`x`$ and one loop at $`y`$. (This diagram was added after a question, see below.)
- **(c)** $`x_{1}`$ connects to $`x_{2}`$ directly; all four legs of $`x`$ connect to the four legs of $`y`$.
- **(d)** $`x_{1}`$ connects to $`x_{2}`$; two legs of $`x`$ connect to two legs of $`y`$, and the other two legs of $`x`$, and of $`y`$, connect to themselves: some of the $`\phi ( x )`$ are contracted with $`\phi ( y )`$ and some with themselves.
- **(e)** $`x_{1}`$ connects to $`x_{2}`$; the legs of $`x`$ only contract with themselves, and so do the legs of $`y`$: a figure eight at $`x`$ and a figure eight at $`y`$.

![Figure 11.2](images/notes-lec11-fig2.svg)

_Figure 11.2: The diagrams (a), (b) and (b′) of the second-order term, with the combinatorial factors of (a) and (b) (board at ▶ 43:25)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 43:25](images/notes-lec11-fig2.png)

</details>

![Figure 11.3](images/notes-lec11-fig3.svg)

_Figure 11.3: The diagrams (c), (d) and (e), in which the external points connect to each other, with their combinatorial factors (board at ▶ 44:40)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 44:40](images/notes-lec11-fig3.png)

</details>

**11.4.4 Combinatorial Factors**

<sup>[▶ 37:50](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=2270s)</sup>

The diagrams give all possible patterns of contraction. For each we also have to find the combinatorial factor: the number of contractions that give this diagram, times the coefficient of [(11.10)](#eq-11.10). We work out two examples and just write down the answers for the rest.

**Diagram (a).** There are actually two diagrams: $`x_{1}`$ and $`x_{2}`$ can connect to $`x`$, or both can connect to $`y`$. Since $`x`$ and $`y`$ are symmetric, we draw only one of them and include a factor of $`2`$. Then $`x_{1}`$ has four possibilities to connect to $`x`$, and $`x_{2}`$ has three. The first of the two remaining $`\phi ( x )`$ has four possibilities to connect to $`y`$, and the other has three. After that, the two remaining $`\phi ( y )`$ just have to connect with each other. So

<a id="eq-11.11"></a>

```math
\text{(a)} : \qquad \frac{1}{2} \left( \frac{- i \lambda}{4 !} \right)^{2} \cdot 2 \cdot 4 \cdot 3 \cdot 4 \cdot 3 = - \lambda^{2} \left( \frac{1}{2} \right)^{2} . \qquad \text{(11.11)}
```

**Diagram (b).** Again $`x_{1}`$ can connect either to $`x`$ or to $`y`$; the two diagrams are the same with $`x`$ and $`y`$ flipped, so we draw one and include a factor of $`2`$. Then $`x_{1}`$ has four possibilities to connect to one of the $`\phi ( x )`$, and $`x_{2}`$ has four possibilities to connect to one of the $`\phi ( y )`$. After that, three $`\phi ( x )`$ and three $`\phi ( y )`$ are left. The first $`\phi ( x )`$ has three possibilities to connect to $`y`$, the next one has two, and that is it. So

<a id="eq-11.12"></a>

```math
\text{(b)} : \qquad \frac{1}{2} \left( \frac{- i \lambda}{4 !} \right)^{2} \cdot 2 \cdot 4 \cdot 4 \cdot 3 \cdot 2 = - \frac{\lambda^{2}}{3 !} . \qquad \text{(11.12)}
```

Diagram (b′) is left as an exercise. For the others, the answers are written down for you to check yourself later:

<a id="eq-11.13"></a>

```math
\begin{aligned} \text{(c)} : \qquad & - \frac{1}{2} \frac{\lambda^{2}}{( 4 ! )^{2}} \cdot 4 \cdot 3 \cdot 2 = - \frac{\lambda^{2}}{2} \frac{1}{4 !} , \\ \text{(d)} : \qquad & - \frac{1}{2} \frac{\lambda^{2}}{( 4 ! )^{2}} \cdot 2 \cdot 3 \cdot 4 \cdot 3 = - \frac{\lambda^{2}}{16} , \\ \text{(e)} : \qquad & - \frac{1}{2} \frac{\lambda^{2}}{( 4 ! )^{2}} \cdot 3^{2} = - \frac{\lambda^{2}}{2} \left( \frac{1}{8} \right)^{2} . \end{aligned} \qquad \text{(11.13)}
```

From the questions:

- In (a), after $`x_{1}`$ and $`x_{2}`$ are connected to $`x`$, two $`\phi ( x )`$ remain, and they have to connect with $`y`$. The first has four possibilities because there are four $`\phi ( y )`$; that is the factor of $`4`$. The other then has three; that is the factor of $`3`$. Once this is done, the remaining legs of $`y`$ just have to connect with themselves.
- A student asked for the diagram in which $`x_{1}`$ goes to $`x`$, with a loop at $`x`$, $`x`$ goes to $`y`$, with a loop at $`y`$, and $`y`$ goes to $`x_{2}`$. It is possible and had been forgotten; it is (b′) above. The list is meant for illustration and does not aim at completeness.

> [!NOTE]
> **Note by Claude.** The lecture introduces the list with "there are five inequivalent ways" and then adds (b′). Counting as above, (b′) has $`2 \cdot 4 \cdot 4 \cdot 3 \cdot 3 = 288`$ contractions, which gives $`- \lambda^{2} \left( \frac{1}{2} \right)^{2}`$, the same as (a). One more diagram is not on the board: $`x_{1}`$ and $`x_{2}`$ connect to $`x`$, with a loop at $`x`$, and $`y`$ forms a separate figure eight; it has $`2 \cdot 4 \cdot 3 \cdot 3 = 72`$ contractions and gives $`- \frac{\lambda^{2}}{16}`$. With it the count is complete: $`288 + 192 + 288 + 24 + 72 + 9 + 72 = 945 = 9 \cdot 7 \cdot 5 \cdot 3`$, the number of ways to contract ten fields in pairs.

**11.4.5 A Better Trick: Symmetry Factors**

<sup>[▶ 45:06](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=2706s)</sup>

Here we can already observe some patterns. One can count in this way for each individual diagram, the factors of $`4`$, of $`3`$, and so on. It is not difficult, but it is tedious. There is a better way to do it, which rests on two observations.

1. **At order $`\lambda^{n}`$ there is a factor $`\frac{1}{n !}`$ from expanding the exponential.** But at this order there are also $`n`$ vertices, because each power of $`\lambda`$ comes with a vertex, and they are all symmetric in the contraction. If there is one way to contract, one gets another way by permuting the vertices. Permuting the $`n`$ interaction vertices gives a factor of $`n !`$. These two factors cancel, modulo symmetries in permuting vertices: if some of the permutations give the same diagram, one of course does not get $`n !`$.

2. **Each vertex comes with $`- \frac{i \lambda}{4 !} \phi^{4}`$.** The four $`\phi`$'s are symmetric with each other; none of them is special. If each $`\phi`$ in $`\phi^{4}`$ contracts differently, then permuting the $`\phi`$'s leads to contractions that should also be included, and the permutations of the four $`\phi`$'s give $`4 !`$. The two $`4 !`$ cancel, again modulo symmetries in permuting $`\phi`$'s coming from the same vertex: if two $`\phi`$'s are contracted in the same way, permuting them does not generate a new way.

So there are two kinds of permutations: of the vertices, and of the $`\phi`$'s within each vertex. This means that we can **forget about the factor $`\frac{1}{n !}`$ from the exponential and about the $`\frac{1}{4 !}`$, and treat each vertex as $`( - i \lambda )`$**. In this way we overcount, and then we have to **divide by symmetry factors from permuting vertices and legs**.

Let us go back to the diagrams of Figure 11.2. In (a) there is no symmetry between $`x`$ and $`y`$, so there is no symmetry factor associated with permuting the vertices. But two of the legs coming from the vertex $`x`$ are symmetric, which gives a factor of $`2`$ from permuting them, and again two of the legs coming from $`y`$ are symmetric. That is why we divide by two symmetry factors of $`2`$: the $`\left( \frac{1}{2} \right)^{2}`$ in [(11.11)](#eq-11.11). In (b), $`x`$ and $`y`$ are again not symmetric, because one is contracted with $`x_{1}`$ and the other with $`x_{2}`$; there is no symmetry factor from permuting vertices. But the three legs between $`x`$ and $`y`$ are symmetric; permuting them gives $`3 !`$, the $`\frac{1}{3 !}`$ in [(11.12)](#eq-11.12). The other diagrams are left as an exercise.

<a id="s-11-5"></a>

## 11.5 Feynman Rules in Coordinate Space

<sup>[▶ 55:06](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=3306s)</sup>

We have drawn the diagrams; now we use the diagrams to write down expressions. The rules for writing down expressions from diagrams are called the **Feynman rules**. They are all very intuitive.

1. **Each external point** $`x_{1}`$ comes with a factor of $`1`$. There is always one line coming out of an external point, because its field has to be contracted with something.
2. **Each propagator**, a line with the two endpoints $`x`$ and $`y`$, gives a factor $`G_{F}^{( 0 )} ( x - y )`$.
3. **Each vertex**, a point $`x`$ with four legs, gives $`- i \lambda \int d^{4} x`$.
4. **Divide by the symmetry factor** of the diagram.

So one draws all possible diagrams, with a line for each propagator and with the vertices, and from each diagram one writes down the analytic expression by applying these rules. As an exercise, write down the analytic expression for each of the diagrams above. We do one example, diagram (b). There are two vertices, each with a factor $`- i \lambda`$ and an integration, $`d^{4} x`$ and $`d^{4} y`$; for each propagator there is a factor $`G_{F}^{( 0 )}`$; and finally we divide by the symmetry factor $`3 !`$ from the permutations of the three lines between $`x`$ and $`y`$:

<a id="eq-11.14"></a>

```math
\text{(b)} : \qquad \frac{( - i \lambda )^{2}}{3 !} \int d^{4} x \, d^{4} y \; G_{F}^{( 0 )} ( x_{1} - x ) \left( G_{F}^{( 0 )} ( x - y ) \right)^{3} G_{F}^{( 0 )} ( y - x_{2} ) . \qquad \text{(11.14)}
```

> [!NOTE]
> **Note by Claude.** The board has only $`\frac{( - i \lambda )^{2}}{3 !} \int d^{4} x \, d^{4} y \left( G_{F}^{( 0 )} ( x - y ) \right)^{3}`$, without the propagators of the two external lines. By rule 2 the line from $`x_{1}`$ to $`x`$ and the line from $`y`$ to $`x_{2}`$ each give a propagator too, as in the last term of [(11.8)](#eq-11.8); in the momentum-space expression [(11.23)](#eq-11.23) of the same diagram the lecture includes them, as the two factors that depend on $`p`$ only.

Later one does not even have to write down an expression like [(11.10)](#eq-11.10). At each order there is a certain number of external points and, at $`n`$-th order, $`n`$ vertices. One connects them with lines in all possible ways, and these are all the possible contributions.

<a id="s-11-6"></a>

## 11.6 Feynman Rules in Momentum Space

<sup>[▶ 1:00:36](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=3636s)</sup>

These are the Feynman rules in coordinate space. It is also convenient to go to momentum space.

**11.6.1 Correlation Functions in Momentum Space**

<sup>[▶ 1:01:10](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=3670s)</sup>

For an $`n`$-point function $`G_{n} ( x_{1} , \ldots , x_{n} )`$ we define the Fourier transform in the standard way,

<a id="eq-11.15"></a>

```math
\int d^{4} x_{1} \cdots d^{4} x_{n} \; e^{- i p_{1} \cdot x_{1} - \cdots - i p_{n} \cdot x_{n}} \, G_{n} ( x_{1} , \ldots , x_{n} ) \equiv ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} ) \, G_{n} ( p_{1} , \ldots , p_{n} ) . \qquad \text{(11.15)}
```

Because of translation symmetry we expect that the total momentum is conserved, so the Fourier transform must contain a delta function of momentum conservation. Our convention is that the correlation function in momentum space, $`G_{n} ( p_{1} , \ldots , p_{n} )`$, is defined without this factor: it is the coefficient of the delta function.

To see that there is such a factor, we use the same argument by which the two-point function is a function of $`x_{1} - x_{2}`$ only. For the $`n`$-point function one can take one point as the reference point and subtract its coordinate from all the others; it does not matter which point one chooses. With $`x_{n}`$ as the reference point, the last argument becomes zero:

<a id="eq-11.16"></a>

```math
\text{From translation symmetry:} \qquad G_{n} ( x_{1} , \ldots , x_{n} ) = G ( x_{1} - x_{n} , x_{2} - x_{n} , \ldots , 0 ) . \qquad \text{(11.16)}
```

Inserting this into [(11.15)](#eq-11.15), one always finds the delta function; this is a simple exercise.

The Feynman propagator of the free theory in momentum space is

<a id="eq-11.17"></a>

```math
G_{F}^{( 0 )} ( k ) = \frac{- i}{k^{2} + m^{2} - i \epsilon} . \qquad \text{(11.17)}
```

In a diagram it is again a line, but now the line is labeled by the momentum $`k`$, with an arrow that denotes the direction in which the momentum flows.

**11.6.2 Momentum Conservation at Each Vertex**

<sup>[▶ 1:06:26](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=3986s)</sup>

Now look at a vertex. At each vertex we have an integration. Suppose the four $`\phi`$'s of the vertex $`x`$ are contracted with four different points $`y_{1}`$, $`y_{2}`$, $`y_{3}`$, $`y_{4}`$. At such a vertex we have the expression

<a id="eq-11.18"></a>

```math
\int d^{4} x \; G_{F}^{( 0 )} ( x - y_{1} ) \, G_{F}^{( 0 )} ( x - y_{2} ) \, G_{F}^{( 0 )} ( x - y_{3} ) \, G_{F}^{( 0 )} ( x - y_{4} ) . \qquad \text{(11.18)}
```

We write each of the propagators in terms of momentum space. For the first one,

<a id="eq-11.19"></a>

```math
G_{F}^{( 0 )} ( x - y_{1} ) = \int \frac{d^{4} k_{1}}{( 2 \pi )^{4}} \; e^{i k_{1} \cdot ( x - y_{1} )} \, G_{F}^{( 0 )} ( k_{1} ) , \qquad \text{(11.19)}
```

and similarly for the others. The first propagator then contains $`e^{i k_{1} \cdot x}`$, the second $`e^{i k_{2} \cdot x}`$, the third $`e^{i k_{3} \cdot x}`$ and the fourth $`e^{i k_{4} \cdot x}`$, and there is no other dependence on $`x`$. The integration over $`x`$ therefore just gives a delta function: [(11.18)](#eq-11.18) is always

<a id="eq-11.20"></a>

```math
\propto ( 2 \pi )^{4} \delta^{( 4 )} ( k_{1} + k_{2} + k_{3} + k_{4} ) . \qquad \text{(11.20)}
```

**Momentum is conserved at each vertex.** In the diagram we draw the four momenta $`k_{1} , \ldots , k_{4}`$ at the vertex with the same convention for all of them; it does not matter whether they are all drawn outgoing or all ingoing. Nor does it matter what the $`y_{i}`$ are: each can be an external point or another internal point.

> [!NOTE]
> **Note by Claude.** For [(11.19)](#eq-11.19) the board has only the expression $`\int d^{4} k_{1} \, e^{i k_{1} \cdot ( x - y_{1} )} \, G_{F}^{( 0 )} ( k_{1} )`$ under the first propagator of [(11.18)](#eq-11.18), without the $`( 2 \pi )^{4}`$ in the measure. With the measure $`\frac{d^{4} k}{( 2 \pi )^{4}}`$, which the lecture uses in the rules below, $`\int d^{4} x \, e^{i ( k_{1} + k_{2} + k_{3} + k_{4} ) \cdot x}`$ is exactly the factor [(11.20)](#eq-11.20).

From the questions:

- Should the Feynman rules not be restricted to connected diagrams? This will be discussed later. Here we give the general rules; the finer points of how to enumerate all possible diagrams come afterwards.
- Can $`G_{n} ( p_{1} , \ldots , p_{n} )`$ be obtained as an expectation value of a product of the field operators in momentum space? Not for time-ordered functions: one really has to find the final expression in coordinate space and then do the Fourier transform. For Wightman functions one can.

**11.6.3 The Rules**

<sup>[▶ 1:11:10](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=4270s)</sup>

To compute $`G_{n} ( p_{1} , \ldots , p_{n} )`$ we use the following rules.

1. **Each external point** is associated with a momentum $`p_{i}`$ and a factor of $`1`$. One still draws a line from it, but now the line carries the momentum $`p_{i}`$, because the Fourier transform of this line has a momentum.
2. **Each propagator**, a line with momentum $`p`$, gives $`\dfrac{- i}{p^{2} + m^{2} - i \epsilon}`$.
3. **Each vertex** gives a factor $`- i \lambda`$. Impose momentum conservation at each vertex.
4. **Integrate over each undetermined momentum** with $`\displaystyle \int \frac{d^{4} p_{i}}{( 2 \pi )^{4}}`$. When we Fourier transform, each line comes with a momentum integration. Some of these integrations can be removed by the delta functions of momentum conservation at the vertices. A number of them are left, and each undetermined momentum has to be integrated over.
5. **Divide by the symmetry factor.** The symmetry factor is the same in coordinate space and in momentum space.

This is the way to write down the momentum-space expression for each diagram.

**11.6.4 Example: Diagram (b) in Momentum Space**

<sup>[▶ 1:15:12](https://www.youtube.com/watch?v=pWHUGzxzPNk&t=4512s)</sup>

We still have a couple of minutes, so we do diagram (b) of Figure 11.2 as an example. In momentum space the diagram is the same; we just label the lines by momenta (Figure 11.4).

![Figure 11.4](images/notes-lec11-fig4.svg)

_Figure 11.4: Diagram (b) in coordinate space (top left), with a momentum on each line (below it), and with momentum conservation imposed (top middle), together with its expression in momentum space (board at ▶ 1:19:50)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:19:50](images/notes-lec11-fig4.png)

</details>

The external line at $`x_{1}`$ has momentum $`p_{1}`$ and the external line at $`x_{2}`$ has momentum $`p_{2}`$. We call the momenta of the three internal lines $`k_{1}`$, $`k_{2}`$, $`k_{3}`$; one can assign the directions of the momenta as one wants. With the directions drawn in the figure, momentum conservation at the vertex $`x`$ and at the vertex $`y`$ (where all the momenta go away from the vertex) gives

<a id="eq-11.21"></a>

```math
p_{1} = k_{1} + k_{2} + k_{3} , \qquad p_{2} = - ( k_{1} + k_{2} + k_{3} ) = - p_{1} . \qquad \text{(11.21)}
```

So $`p_{2} = - p_{1}`$. This makes perfect sense: momentum is conserved, so if the momentum $`p_{1}`$ goes out on one side, the momentum $`p_{1}`$ must come in on the other, and $`p_{2}`$ was drawn with the opposite sign. With this simplification we can draw the diagram with one momentum $`p`$ flowing through it: both external lines carry $`p`$, two of the internal lines carry $`k_{1}`$ and $`k_{2}`$, and $`k_{3}`$ is solved in terms of them,

<a id="eq-11.22"></a>

```math
k_{3} = p - k_{1} - k_{2} . \qquad \text{(11.22)}
```

Now we write down the expression. There are two vertices, $`( - i \lambda )^{2}`$. There are two undetermined momenta, $`k_{1}`$ and $`k_{2}`$, which are integrated over; the external momentum $`p`$ is fixed. Then there is one propagator for each of the three internal lines, and one for each of the two external lines, which have the same momentum $`p`$. Finally we divide by the symmetry factor $`3 !`$:

<a id="eq-11.23"></a>

```math
\frac{( - i \lambda )^{2}}{3 !} \left( \int \frac{d^{4} k_{1}}{( 2 \pi )^{4}} \frac{d^{4} k_{2}}{( 2 \pi )^{4}} \; \frac{- i}{k_{1}^{2} + m^{2} - i \epsilon} \; \frac{- i}{k_{2}^{2} + m^{2} - i \epsilon} \; \frac{- i}{( p - k_{1} - k_{2} )^{2} + m^{2} - i \epsilon} \right) \left( \frac{- i}{p^{2} + m^{2} - i \epsilon} \right)^{2} . \qquad \text{(11.23)}
```

This is the expression for this diagram in momentum space.

---

[← Lecture 10 Notes](13a-lecture-10-notes.md) · [Contents](00-contents.md) · [Lecture 11: transcript](14-lecture-11-computation-of-correlation-functions-in-perturbation-theory-and-feynman-diagrams.md) · [Lecture 12 Notes →](15a-lecture-12-notes.md)
