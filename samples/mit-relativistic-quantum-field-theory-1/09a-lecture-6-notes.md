<!-- pdf2md:added -->
[← Lecture 5 Notes](08a-lecture-5-notes.md) · [Contents](00-contents.md) · [Lecture 6: transcript](09-lecture-6-propagators-and-green-functions.md) · [Lecture 7 Notes →](10a-lecture-7-notes.md)

---

# Lecture 6 Notes

<sup>Lecture 6 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=L2vNqnov1rs), the text between them is rewritten from the [transcript](09-lecture-6-propagators-and-green-functions.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-6-feb-22-2023"></a>Lecture 6 (Feb. 22, 2023)

_No localized states in QFT, definitions of the different types of propagators (Green functions) and their properties, explicit evaluation of Green functions for a free scalar, prescriptions of complex contours for the retarded and Feynman propagators._

<a id="s-6-1"></a>

## 6.1 Recap: The Propagator in Non-Relativistic Quantum Mechanics

<sup>[▶ 0:11](https://www.youtube.com/watch?v=L2vNqnov1rs&t=11s)</sup>

At the end of the last lecture we started to talk about propagators (on the board this part is headed "2.4 Propagators"). In non-relativistic quantum mechanics, in the Heisenberg picture, we can introduce the position eigenvector

<a id="eq-6.1"></a>

```math
| \vec{x} , t \rangle , \qquad \text{(6.1)}
```

the eigenvector of the position operator at time $`t`$ with eigenvalue $`\vec{x}`$. From it one constructs the propagator

<a id="eq-6.2"></a>

```math
\langle \vec{x} , t | \vec{x}' , t' \rangle . \qquad \text{(6.2)}
```

This is a powerful object if one knows how to compute it: given the wave function at time $`t'`$, one finds the wave function at a later time just by integrating it against the propagator,

<a id="eq-6.3"></a>

```math
\psi ( \vec{x} , t ) = \int d^{3} \vec{x}' \, \langle \vec{x} , t | \vec{x}' , t' \rangle \, \psi ( \vec{x}' , t' ) . \qquad \text{(6.3)}
```

<a id="s-6-2"></a>

## 6.2 No Localized States in Quantum Field Theory

<sup>[▶ 1:31](https://www.youtube.com/watch?v=L2vNqnov1rs&t=91s)</sup>

Is there an analogous object in field theory? In quantum field theory there is **no natural way to define a localized state** such as $`| \vec{x} , t \rangle`$, so there is no counterpart of [(6.2)](#eq-6.2). There are two reasons.

**There is no position operator.** In field theory $`\vec{x}`$ is a label, no longer an operator; the operator is $`\phi`$. Without a position operator there is no natural way to define the eigenvector that would be the localized state.

**There is a fundamental obstruction from Lorentz symmetry.** One can show that a state localized in space is not Lorentz covariant. The proof is by contradiction. Suppose there exist some states $`| \vec{x} , t \rangle`$ satisfying

<a id="eq-6.4"></a>

```math
\langle \vec{x} , t | \vec{x}' , t \rangle = \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(6.4)}
```

This is by definition what we mean by a state localized at a point: evaluated at the same time, the overlap must be a delta function. It is the property that [(6.2)](#eq-6.2) has when $`t' = t`$. But this notion cannot be defined covariantly, because the three-dimensional spatial delta function is not a covariant object; it does not transform nicely under Lorentz transformations. If $`U_{\Lambda}`$ is the unitary operator generating a Lorentz transformation (discussed [last time](08-lecture-5-complex-scalar-field-theory-and-anti-particle.md)), one can show that

<a id="eq-6.5"></a>

```math
U_{\Lambda} | \vec{x} , t \rangle \neq | \Lambda \vec{x} , \Lambda t \rangle , \qquad \text{(6.5)}
```

where $`\Lambda \vec{x}`$ and $`\Lambda t`$ are a shorthand for the Lorentz transformation of the vector $`( t , \vec{x} )`$. You check this explicitly in [problem set 3](43-problem-set-3.md). So such a state can at most be defined in some frame; if one changes the frame, the state is no longer localized. The concept is not compatible with Lorentz symmetry.

<a id="s-6-3"></a>

## 6.3 The Closest Analogue in QFT

<sup>[▶ 7:35](https://www.youtube.com/watch?v=L2vNqnov1rs&t=455s)</sup>

Whenever we write $`x`$ without an arrow, it is a shorthand for the full four-vector, including both space and time. Consider a real scalar field theory and define

<a id="eq-6.6"></a>

```math
| x \rangle \equiv \phi ( x ) | 0 \rangle , \qquad \langle x | \equiv \langle 0 | \phi ( x ) . \qquad \text{(6.6)}
```

(The field is real, so $`\phi`$ is a hermitian operator.) This is the closest we can get to a position eigenstate. Since $`\phi`$ is a scalar field, it transforms nicely under Lorentz transformations, and the vacuum is invariant under Lorentz transformations. So this object transforms nicely:

<a id="eq-6.7"></a>

```math
U_{\Lambda} | x \rangle = | \Lambda x \rangle . \qquad \text{(6.7)}
```

Now consider the overlap of two such "position eigenstates". From the definition it is the expectation value of $`\phi ( x ) \phi ( x' )`$ in the vacuum,

<a id="eq-6.8"></a>

```math
\langle x | x' \rangle = \langle 0 | \phi ( x ) \phi ( x' ) | 0 \rangle \neq 0 \quad \text{for } t = t' , \; \vec{x} \neq \vec{x}' . \qquad \text{(6.8)}
```

This is why $`| x \rangle`$ is only the closest analogue: the state is Lorentz covariant, but it is **not a localized state**. For a localized state the overlap at equal times would have to be proportional to a delta function, and it is not: it is non-zero for $`\vec{x} \neq \vec{x}'`$. The overlap can be computed explicitly, since we have solved for $`\phi`$ completely in terms of $`a`$ and $`a^{\dagger}`$; we do this towards the end of the lecture ([Section 6.6.2](#s-6-6-2)), and here only quote the result. We will see there that in some sense the state is localized after all.

**Side remark: the "wave function" of a particle**

<sup>[▶ 11:58](https://www.youtube.com/watch?v=L2vNqnov1rs&t=718s)</sup>

$`| x \rangle`$ is not a position eigenstate. But if we treat it as some kind of approximation to one, we can talk about the wave function of a particle. Given a single-particle state $`| \psi \rangle`$ (an arbitrary superposition of the single-particle states $`| k \rangle`$, integrated over the momentum, as in equation [(4.30)](07a-lecture-4-notes.md#eq-4.30) of Lecture 4), we can define its "wave function" as

<a id="eq-6.9"></a>

```math
\psi ( x ) = \langle x | \psi \rangle = \langle 0 | \phi ( x ) | \psi \rangle . \qquad \text{(6.9)}
```

This is the closest analogue of a wave function for a particle that one can define in field theory. For example, take $`| \psi \rangle`$ to be a pure momentum state,

<a id="eq-6.10"></a>

```math
| \psi \rangle = | k \rangle = \sqrt{2 \omega_{\vec{k}}} \, | \vec{k} \rangle . \qquad \text{(6.10)}
```

We know $`\phi`$ explicitly in terms of $`a`$ and $`a^{\dagger}`$, and we know how $`| k \rangle`$ is obtained from the vacuum by acting with $`a^{\dagger}`$. The calculation takes a couple of minutes (and one can essentially guess the answer):

<a id="eq-6.11"></a>

```math
\langle x | k \rangle = \langle 0 | \phi ( x ) | k \rangle = e^{- i \omega_{\vec{k}} t + i \vec{k} \cdot \vec{x}} = u_{\vec{k}} ( t , \vec{x} ) . \qquad \text{(6.11)}
```

This is just the plane wave, with the energy given by $`\omega_{\vec{k}}`$. In this sense it makes sense to call $`\psi ( x )`$ a wave function.

However, $`| \psi ( x ) |^{2}`$ **in general cannot be interpreted as giving the probability of the particle at** $`x`$. One reason is that $`| x \rangle`$ is not a genuine position eigenstate. Another is that in quantum field theory one cannot, in general, separate single-particle states from multi-particle states exactly. In the free theory one can, because there is no interaction; in general one cannot. The reason for making this side remark is that $`\psi ( x )`$ is often used and simply called a wave function. One should keep in mind what the content of this object is: it is not something that can be rigorously defined, mathematically or physically, as a wave function.

From the questions:

- The plane wave in [(6.11)](#eq-6.11) comes out as follows. $`\phi ( x )`$ is expanded in $`a_{\vec{k}} u_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger} u_{\vec{k}}^{*}`$, and $`| k \rangle`$ is obtained by $`a_{\vec{k}}^{\dagger}`$ acting on $`| 0 \rangle`$. Only the $`a`$ part of $`\phi`$ contributes, paired with this $`a^{\dagger}`$, and that part is proportional to $`u_{\vec{k}}`$.

<a id="s-6-4"></a>

## 6.4 Green Functions: Definitions

<sup>[▶ 18:22](https://www.youtube.com/watch?v=L2vNqnov1rs&t=1102s)</sup>

We motivated the object [(6.8)](#eq-6.8) as the overlap of two approximately localized states. Forget about this motivation now: it is a very important object in quantum field theory in its own right, and has its own notation,

<a id="eq-6.12"></a>

```math
G_{+} ( x , x' ) \equiv \langle 0 | \phi ( x ) \phi ( x' ) | 0 \rangle . \qquad \text{(6.12)}
```

We will not say much about its applications. In condensed matter physics, for example, $`\phi`$ may be a continuum description of a spin system; then $`G_{+}`$ measures the correlation between the spins at different locations and different times. Such objects are called **correlation functions**, and they play a very important role there.

For $`x`$ and $`x'`$ at non-equal times, $`\phi ( x )`$ and $`\phi ( x' )`$ in general do not commute: the canonical commutation relations require them to commute only at equal times. So **the ordering of the** $`\phi`$**'s in** $`G_{+}`$ **is important**, and we can consider other objects with different orderings. With $`\phi ( x' )`$ first,

<a id="eq-6.13"></a>

```math
G_{-} ( x , x' ) \equiv \langle 0 | \phi ( x' ) \phi ( x ) | 0 \rangle = \langle x' | x \rangle . \qquad \text{(6.13)}
```

In general $`G_{+}`$ and $`G_{-}`$ are not the same. Since $`\phi ( x )`$ and $`\phi ( x' )`$ do not commute, we can also consider superpositions of the two. The **retarded function** is defined as

<a id="eq-6.14"></a>

```math
G_{R} ( x , x' ) \equiv \theta ( t - t' ) \, \langle 0 | [ \phi ( x ) , \phi ( x' ) ] | 0 \rangle \equiv \theta ( t - t' ) \, \Delta ( x , x' ) , \qquad \text{(6.14)}
```

where $`\Delta ( x , x' )`$ denotes the expectation value of the commutator, which is the difference $`G_{+} - G_{-}`$. $`G_{R}`$ is non-zero only for $`t > t'`$. Sometimes one also uses the **advanced function**

<a id="eq-6.15"></a>

```math
G_{A} ( x , x' ) = - \theta ( t' - t ) \, \Delta ( x , x' ) , \qquad \text{(6.15)}
```

which is non-zero only for $`t' > t`$. Finally, one defines

<a id="eq-6.16"></a>

```math
G_{F} ( x , x' ) = \theta ( t - t' ) \, G_{+} ( x , x' ) + \theta ( t' - t ) \, G_{-} ( x , x' ) : \qquad \text{(6.16)}
```

for $`t > t'`$ one takes $`G_{+}`$, and for $`t' > t`$ one takes $`G_{-}`$.

$`G_{F}`$ is called the **Feynman function**; Feynman was the first to introduce it. $`G_{+}`$ and $`G_{-}`$ are called the **Wightman functions**; they were introduced by other people, but Wightman made many important uses of them in the early days of quantum field theory.

At the moment these may not seem very intuitive, and it may not be clear why we should care about them. For now they are definitions, to be used later, and their meaning will become clear then. $`G_{R}`$ is the quantum version of the retarded function of electromagnetism; in [problem set 4](45-problem-set-4.md) you see an example in which it plays a very important role. $`G_{F}`$ we will use all the time once we consider interactions, which is why it is introduced here. One can also think of these functions as essentially the simplest observables of the system: as correlation functions, they tell us the correlation between $`\phi`$ at different points.

From the questions:

- For spins on a lattice, why should it matter which of $`x`$ and $`x'`$ comes first? At equal times it does not matter. But $`x`$ and $`x'`$ are not at the same time, and then the ordering can matter: doing this measurement first and that one a while later can differ from doing them the other way round.
- $`G_{-} ( x , x' )`$ is $`G_{+}`$ with $`x`$ and $`x'`$ switched, and it is the complex conjugate of $`G_{+} ( x , x' )`$.
- Despite the theta functions, the retarded and advanced functions do have nice properties under Lorentz transformations; see [Section 6.5.3](#s-6-5-3).
- Why do the fields at non-equal times not commute? The canonical commutation relations require them to commute only at equal times. Each field evolves in time. Writing each $`\phi`$ as its expansion in $`a_{\vec{k}} u_{\vec{k}} + a_{\vec{k}}^{\dagger} u_{\vec{k}}^{*}`$ and taking the commutator at $`t \neq t'`$, one gets different terms, and nothing guarantees that they cancel each other as they do at $`t = t'`$. When they do cancel is the subject of [Section 6.5.2](#s-6-5-2).
- These are correlation functions in the vacuum state. In another state one of course gets a different function. In this theory we can compute them in any state (in the lab, in whatever state one prepares), but the vacuum is the simplest.

<a id="s-6-5"></a>

## 6.5 Properties

<sup>[▶ 31:20](https://www.youtube.com/watch?v=L2vNqnov1rs&t=1880s)</sup>

**6.5.1 Equations of Motion**

The field satisfies the operator equation

<a id="eq-6.17"></a>

```math
( - \partial^{2} + m^{2} ) \, \phi = 0 . \qquad \text{(6.17)}
```

The functions above have two arguments, $`x`$ and $`x'`$. When we write a differential operator acting on them, it always refers to $`x`$. Acting with the operator of [(6.17)](#eq-6.17) on $`G_{+}`$ and $`G_{-}`$ immediately gives zero, just because $`\phi ( x )`$ satisfies this equation, and the same holds for $`\Delta`$, which is the difference of the two:

<a id="eq-6.18"></a>

```math
( - \partial^{2} + m^{2} ) \, G_{\pm} ( x , x' ) = 0 , \qquad ( - \partial^{2} + m^{2} ) \, \Delta ( x , x' ) = 0 . \qquad \text{(6.18)}
```

So $`G_{\pm}`$ and $`\Delta`$ satisfy the same equation as the classical equation of motion of $`\phi`$.

For $`G_{R}`$, $`G_{A}`$ and $`G_{F}`$ the story is a little more intricate, because $`\partial^{2}`$ contains time derivatives, and the time derivatives also act on the theta functions, which gives delta functions. Carrying this through (a simple exercise that you should try yourself), one can show that all three satisfy the same equation, with a non-zero right-hand side:

<a id="eq-6.19"></a>

```math
( - \partial^{2} + m^{2} ) \, G_{R , A , F} ( x , x' ) = - i \, \delta^{( 4 )} ( x - x' ) . \qquad \text{(6.19)}
```

The delta function is four-dimensional, in the spatial location and in time. Heuristically, there are two time derivatives in $`\partial^{2}`$. One of them acts on the theta function and gives a delta function in time. The other acts on $`\phi`$ and turns it into $`\pi`$; the equal-time commutator of $`\pi`$ and $`\phi`$ then gives the delta function in the spatial directions. On the board this equation is boxed and called $`( * )`$; we use it in [Section 6.7](#s-6-7).

<a id="s-6-5-2"></a>

**6.5.2 Fields Commute at Space-like Separations**

<sup>[▶ 36:15](https://www.youtube.com/watch?v=L2vNqnov1rs&t=2175s)</sup>

Even though $`\phi ( x )`$ and $`\phi ( x' )`$ in general do not commute, they do commute for space-like separations:

<a id="eq-6.20"></a>

```math
[ \phi ( x ) , \phi ( x' ) ] = 0 \quad \text{for } ( x - x' )^{2} > 0 . \qquad \text{(6.20)}
```

This can be checked by explicit computation: we know the mode expansion of $`\phi`$ and can just evaluate the commutator. There is also a simple alternative derivation, in three small steps.

(a) Consider the commutator itself, as an operator (the hat distinguishes it from its vacuum expectation value $`\Delta`$):

<a id="eq-6.21"></a>

```math
\hat{\Delta} ( x , x' ) \equiv [ \phi ( x ) , \phi ( x' ) ] = \text{c-number} . \qquad \text{(6.21)}
```

It is a c-number, that is, not an operator, for a simple reason: $`\phi`$ is linear in $`a`$ and $`a^{\dagger}`$, so the commutator of $`\phi`$ with $`\phi`$ only ever contains commutators between $`a`$ and $`a^{\dagger}`$, and those are just numbers. Taking the vacuum expectation value of a c-number does not do anything, so in fact $`\hat{\Delta} = \Delta`$.

(b) Consider the operator generating a Lorentz transformation, which we discussed last time,

<a id="eq-6.22"></a>

```math
U_{\Lambda} = e^{\frac{i}{2} \omega_{\mu \nu} M^{\mu \nu}} . \qquad \text{(6.22)}
```

It is unitary, because $`M^{\mu \nu}`$ is hermitian. By definition, it acts on $`\phi`$ as

<a id="eq-6.23"></a>

```math
U_{\Lambda} \, \phi ( x ) \, U_{\Lambda}^{\dagger} = \phi' ( x ) = \phi ( \Lambda^{- 1} x ) , \qquad \text{(6.23)}
```

where $`\phi'`$ is the Lorentz transform of $`\phi`$, which is $`\phi`$ with the inverse Lorentz transformation applied to the coordinates. Now act with $`U_{\Lambda}`$ and $`U_{\Lambda}^{\dagger}`$ on both sides of [(6.21)](#eq-6.21). The c-number does not change, while each field is transformed:

<a id="eq-6.24"></a>

```math
\begin{aligned} \Delta ( x , x' ) &= U_{\Lambda} \, [ \phi ( x ) , \phi ( x' ) ] \, U_{\Lambda}^{\dagger} \\ &= [ \phi ( \Lambda^{- 1} x ) , \phi ( \Lambda^{- 1} x' ) ] \\ &= \Delta ( \Lambda^{- 1} x , \Lambda^{- 1} x' ) . \end{aligned} \qquad \text{(6.24)}
```

So a Lorentz transformation of the two points changes nothing: the value of $`\Delta`$ is the same, because the commutator is a c-number.

> [!NOTE]
> **Note by Claude.** [(6.23)](#eq-6.23) and [(6.24)](#eq-6.24) are as on the board (the $`\Lambda^{- 1}`$ in the last line of [(6.24)](#eq-6.24) and in [(6.25)](#eq-6.25) were put in after a student's question at ▶ 47:36). With [(6.23)](#eq-6.23) one gets $`U_{\Lambda} | x \rangle = | \Lambda^{- 1} x \rangle`$ instead of [(6.7)](#eq-6.7). The problem sets use the other convention: [problem set 4](45-problem-set-4.md), equation (11), has $`U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x )`$, which agrees with [(6.7)](#eq-6.7). The two differ only in which of $`\Lambda`$ and $`\Lambda^{- 1}`$ the operator is named after, and the argument here does not depend on it. The exponent of [(6.22)](#eq-6.22) seems to be written on the board without the $`\tfrac{1}{2}`$; the text has the form of [problem set 3](43-problem-set-3.md), equation (4).

(c) For any space-like separated $`x`$, $`x'`$ we can always find some Lorentz transformation $`\Lambda`$ that brings the two points to equal time,

<a id="eq-6.25"></a>

```math
\Lambda^{- 1} x = ( \tilde{t} , \vec{y} ) , \quad \Lambda^{- 1} x' = ( \tilde{t} , \vec{y}' ) \qquad \Longrightarrow \qquad \Delta ( x , x' ) = 0 , \qquad \text{(6.25)}
```

because by [(6.24)](#eq-6.24) the commutator is then evaluated at equal time, where it vanishes identically by the canonical commutation relations. The statement is very intuitive; this is a precise proof of it.

This also answers a question that some of you asked about canonical quantization. We imposed the canonical commutation relations at a single time: does that break Lorentz symmetry, since we have to choose a time? It does not. For space-like separated points the commutator always vanishes, and two points at equal time in one frame are space-like separated in any other frame. So the equal-time condition is the same no matter which frame one chooses.

An immediate conclusion: for space-like separated $`x`$, $`x'`$ the ordering does not matter, and

<a id="eq-6.26"></a>

```math
G_{+} = G_{-} = G_{F} , \qquad G_{R} = G_{A} = \Delta = 0 . \qquad \text{(6.26)}
```

($`G_{F}`$ is $`G_{+}`$ for $`t > t'`$ and $`G_{-}`$ for $`t' > t`$; when these two are the same, the two theta functions just add up to one.)

<a id="s-6-5-3"></a>

**6.5.3 Dependence on the Separation Only**

<sup>[▶ 50:15](https://www.youtube.com/watch?v=L2vNqnov1rs&t=3015s)</sup>

Due to the spacetime translation and Lorentz symmetries of the vacuum state $`| 0 \rangle`$, one can show that

<a id="eq-6.27"></a>

```math
G ( x , x' ) = G ( x - x' ) = G ( ( x - x' )^{2} ) , \qquad G = G_{R} , \, G_{A} , \, G_{\pm} , \, G_{F} , \, \Delta . \qquad \text{(6.27)}
```

Any of these functions depends only on the difference of its two arguments, and in fact only on the four-distance between them. The argument is simple and is left for you to show yourself. This is a very powerful statement. Naively each function depends on two arguments with four components each, so it is a function of eight variables; once all the symmetries are used, it is a function of a single variable. It also answers the earlier question: despite the theta functions, these functions have nice properties under Lorentz transformations.

> [!NOTE]
> **Note by Claude.** The exercise is problem 1 of [problem set 4](45-problem-set-4.md), and the result there is a little more precise than [(6.27)](#eq-6.27): $`G_{F} ( x , x' ) = G ( ( x - x' )^{2} )`$, while $`G_{+} ( x , x' ) = \theta ( t - t' ) \, G ( ( x - x' )^{2} ) + \theta ( t' - t ) \, G^{*} ( ( x - x' )^{2} )`$, with $`G`$ real for space-like separations. For time-like separations the sign of $`t - t'`$ cannot be changed by a Lorentz transformation [(6.22)](#eq-6.22), and $`G_{\pm}`$, $`\Delta`$, $`G_{R}`$ and $`G_{A}`$ may depend on it as well as on $`( x - x' )^{2}`$.

From the questions:

- $`( x - x' )^{2}`$ in [(6.20)](#eq-6.20) is the four-distance squared, the separation between the two points.
- [(6.19)](#eq-6.19) says that these functions are Green's functions of the Klein-Gordon operator. Why should a correlator in the vacuum state give a Green's function? Classically one simply defines such functions by the equation. Here we say that in quantum field theory they can be written as these expectation values. In a theory as simple as this one, one can see it essentially by inspection. In more complicated theories one can derive it: the retarded Green function can always be written as in [(6.14)](#eq-6.14). This holds already in quantum mechanics, though it takes a little calculation to see it.
- Why only $`x - x'`$? With translation symmetry any point can be chosen as the reference point; choosing $`x'`$ to be the origin, only the separation of $`x`$ from $`x'`$ matters. Lorentz symmetry then says that only the distance matters, not the direction.
- The commutator $`\Delta`$ has this property too.
- [(6.27)](#eq-6.27) is true in general, not only for space-like separated points. But it holds only in the vacuum state: the key is that the vacuum is invariant under these transformations.

<a id="s-6-6"></a>

## 6.6 Explicit Expressions

<sup>[▶ 54:50](https://www.youtube.com/watch?v=L2vNqnov1rs&t=3290s)</sup>

The properties above follow from symmetries alone, without any explicit calculation. Now we calculate the functions explicitly, and we will see that they satisfy these properties.

**6.6.1 The Wightman Function**

We start with $`G_{+} ( x , x' ) = \langle x | x' \rangle`$, and put in the mode expansions of $`\phi ( x )`$ and $`\phi ( x' )`$:

<a id="eq-6.28"></a>

```math
\begin{aligned} G_{+} ( x , x' ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{d^{3} \vec{k}'}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \frac{1}{\sqrt{2 \omega_{\vec{k}'}}} \, \langle 0 | & \left( a_{\vec{k}} \, u_{\vec{k}} ( x ) + a_{\vec{k}}^{\dagger} \, u_{\vec{k}}^{*} ( x ) \right) \\ & \times \left( a_{\vec{k}'} \, u_{\vec{k}'} ( x' ) + a_{\vec{k}'}^{\dagger} \, u_{\vec{k}'}^{*} ( x' ) \right) | 0 \rangle . \end{aligned} \qquad \text{(6.28)}
```

The first bracket is $`\phi ( x )`$ and the second is $`\phi ( x' )`$. This has become an exercise in harmonic oscillators. $`a_{\vec{k}'}`$ in the second bracket annihilates the vacuum, and the term with two $`a^{\dagger}`$ vanishes between the vacua as well. The only term that does not vanish is $`a_{\vec{k}} \, u_{\vec{k}} ( x )`$ of the first bracket combined with $`a_{\vec{k}'}^{\dagger} \, u_{\vec{k}'}^{*} ( x' )`$ of the second. Its expectation value in the vacuum is a delta function, and one finds

<a id="eq-6.29"></a>

```math
\begin{aligned} G_{+} ( x , x' ) &= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} \, e^{- i \omega_{\vec{k}} ( t - t' ) + i \vec{k} \cdot ( \vec{x} - \vec{x}' )} \\ &= \int \frac{d^{4} k}{( 2 \pi )^{4}} \, 2 \pi \, \theta ( k^{0} ) \, \delta ( k^{2} + m^{2} ) \, e^{i k \cdot ( x - x' )} . \end{aligned} \qquad \text{(6.29)}
```

In the first line $`\omega_{\vec{k}}`$ is on shell. The second line is a more general form of the same thing: there the four-momentum $`k`$ is unconstrained, the delta function enforces that it is on shell, and $`\theta ( k^{0} )`$ makes $`k^{0}`$ positive. One can see that the second line leads back to the first.

Similarly one can find the integral expressions for $`G_{R}`$, $`G_{A}`$ and $`G_{F}`$; they are not given here.

From the questions:

- The factors $`1 / \sqrt{2 \omega_{\vec{k}}}`$ in the mode expansion are there for the normalization of $`a`$ and $`a^{\dagger}`$: they give the commutator of $`a`$ and $`a^{\dagger}`$ its standard form.

<a id="s-6-6-2"></a>

**6.6.2 Equal Times: The Correlation Length**

<sup>[▶ 59:50](https://www.youtube.com/watch?v=L2vNqnov1rs&t=3590s)</sup>

Earlier we said that $`G_{+}`$ is the overlap of $`| x \rangle`$ and $`| x' \rangle`$. Let us see in what sense it is like a delta function at equal times. For $`t = t'`$, [(6.29)](#eq-6.29) becomes

<a id="eq-6.30"></a>

```math
G_{+} ( x , x' ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} \, e^{i \vec{k} \cdot ( \vec{x} - \vec{x}' )} = \langle x | x' \rangle \neq 0 . \qquad \text{(6.30)}
```

This integral is clearly non-zero, which is why we said that $`| x \rangle`$ is not a localized state. Without the factor $`1 / 2 \omega_{\vec{k}}`$ the integral would be a delta function; with it, it is not.

The integral can nevertheless be evaluated exactly. By rotational symmetry it depends only on the distance $`r = | \vec{x} - \vec{x}' |`$ between the two points: the factor $`1 / 2 \omega_{\vec{k}}`$ depends only on the magnitude of $`\vec{k}`$, so this is a standard Fourier transform of a spherically symmetric function. Evaluating it explicitly (you are urged to do it yourself) gives a modified Bessel function,

<a id="eq-6.31"></a>

```math
G_{+} ( r ) \propto \frac{1}{r} K_{1} ( m r ) \sim e^{- m r} \quad \text{for } m r \gg 1 . \qquad \text{(6.31)}
```

At large $`r`$ the function goes to zero, and it does so exponentially.

> [!NOTE]
> **Note by Claude.** The board has $`G_{+} ( r ) \propto K_{0} ( m r )`$. Doing the integral [(6.30)](#eq-6.30) in three space dimensions gives $`G_{+} ( r ) = \frac{m}{4 \pi^{2} r} K_{1} ( m r )`$: the angular integration leaves $`\frac{1}{4 \pi^{2} r} \int_{0}^{\infty} dk \, \frac{k \sin k r}{\sqrt{k^{2} + m^{2}}}`$, and this integral is $`- \frac{d}{d r} K_{0} ( m r ) = m K_{1} ( m r )`$. ($`K_{0} ( m r ) / 2 \pi`$ is the result in one space dimension.) Both functions fall off as $`e^{- m r}`$ times a power of $`r`$ for $`m r \gg 1`$, so the conclusion drawn from the board is not affected.

Now we can see in what sense $`| x \rangle`$ is an approximately localized state. The overlap is not zero, but for

<a id="eq-6.32"></a>

```math
r \gg \frac{1}{m} \equiv \xi \qquad \text{(6.32)}
```

$`G_{+} ( r )`$ is exponentially small. (The board shows a small disc of radius $`1 / m = \xi`$.) So even though $`| x \rangle`$ is not a perfectly localized state, it is **localized to within a distance** $`1 / m`$: if two points are separated by more than $`1 / m`$, the overlap becomes very small. In the language of condensed matter physics, where $`G_{+}`$ is read as the correlation function of $`\phi ( x )`$ and $`\phi ( x' )`$, $`\xi`$ is called the **correlation length**: beyond the distance $`\xi`$ the values of $`\phi`$ are no longer correlated.

$`1 / m`$ is essentially the Compton wavelength of the particle. Once one goes outside the Compton wavelength of the particle, the overlap becomes very small. This makes perfect physical sense.

From the questions:

- Is this localization length a manifestation of the uncertainty principle? In some sense. Here we are in the vacuum state, and the state itself does not have any energy; $`1 / m`$ is just the Compton wavelength of the particle itself, a static one.
- What does a correlation mean in the vacuum state? There are still fluctuations; this is quantum mechanics. One can calculate the analogous object for a harmonic oscillator, $`\langle 0 | x ( t ) x ( t' ) | 0 \rangle`$, and it is also non-zero, just because of the fluctuations.

**6.6.3 Momentum Space**

<sup>[▶ 1:06:30](https://www.youtube.com/watch?v=L2vNqnov1rs&t=3990s)</sup>

In the future we will often need the expressions of these functions in momentum space rather than in coordinate space. Our convention for the Fourier transform is

<a id="eq-6.33"></a>

```math
G ( k ) = \int d^{4} x \; G ( x ) \, e^{- i k \cdot x} , \qquad G ( x - x' ) = \int \frac{d^{4} k}{( 2 \pi )^{4}} \, e^{i k \cdot ( x - x' )} \, G ( k ) . \qquad \text{(6.33)}
```

Here $`x`$ and $`k`$ are four-vectors. We use the same letter $`G`$ for the function and its Fourier transform, and distinguish them only by the argument $`k`$ or $`x`$; it is annoying to always put a tilde above it. (In [(6.29)](#eq-6.29) we already see explicitly that $`G_{+}`$ is a function of the separation $`x - x'`$ only.)

Comparing the second form of [(6.29)](#eq-6.29) with [(6.33)](#eq-6.33), we immediately conclude for the Wightman function that

<a id="eq-6.34"></a>

```math
G_{+} ( k ) = 2 \pi \, \theta ( k^{0} ) \, \delta ( k^{2} + m^{2} ) . \qquad \text{(6.34)}
```

<a id="s-6-7"></a>

## 6.7 Contours for the Retarded, Advanced and Feynman Functions

<sup>[▶ 1:11:03](https://www.youtube.com/watch?v=L2vNqnov1rs&t=4263s)</sup>

For $`G_{F}`$, $`G_{R}`$ and $`G_{A}`$ we could get the momentum-space expressions by the same procedure: plug in the mode expansions, labor through, write the final answer as a four-momentum integral, and read it off. But to find $`G_{F} ( k )`$ and $`G_{R , A} ( k )`$ it is much easier to start from the equation $`( * )`$, that is [(6.19)](#eq-6.19), which they all satisfy. We Fourier transform both sides. On the left-hand side each derivative just gives a $`k`$, the standard rule for Fourier transforms, so $`- \partial^{2} + m^{2}`$ becomes $`k^{2} + m^{2}`$. On the right-hand side the Fourier transform of the delta function is just one. Writing $`G`$ for any of the three,

<a id="eq-6.35"></a>

```math
( k^{2} + m^{2} ) \, G = - i \qquad \Longrightarrow \qquad G ( k ) = \frac{- i}{k^{2} + m^{2}} . \qquad \text{(6.35)}
```

So we can immediately write down the expression in momentum space. But now we have two problems.

- At $`k^{2} = - m^{2}`$ there is a singularity. ($`k`$ is not on shell here: the Fourier transform is defined for general $`k`$. But at the on-shell values of $`k`$ the expression is singular.)
- We have defined three different functions, but [(6.35)](#eq-6.35) seems to have a unique solution. That seems to say that all three are the same. But if one calculates them, going through the theta functions, they are not the same.

It turns out that these two problems are related. Consider the coordinate-space expression obtained by the Fourier transform of [(6.35)](#eq-6.35),

<a id="eq-6.36"></a>

```math
G ( x - x' ) = \int \frac{d^{4} k}{( 2 \pi )^{4}} \, \frac{- i}{k^{2} + m^{2}} \, e^{i k \cdot ( x - x' )} , \qquad d^{4} k = d \omega \, d^{3} \vec{k} , \qquad \text{(6.36)}
```

and write the denominator out explicitly, with $`\omega = k^{0}`$:

<a id="eq-6.37"></a>

```math
\frac{1}{k^{2} + m^{2}} = \frac{1}{- \omega^{2} + \vec{k}^{2} + m^{2}} = \frac{1}{- \omega^{2} + \omega_{\vec{k}}^{2}} , \qquad \text{singular at } \omega = \pm \omega_{\vec{k}} . \qquad \text{(6.37)}
```

The singularities sit where the on-shell condition is satisfied. But these two points are real values of $`\omega`$, and the $`\omega`$ integral in [(6.36)](#eq-6.36) runs along the real axis from $`- \infty`$ to $`+ \infty`$. The singularities lie on the integration contour, the integrand is singular there, and so the integral is not well defined.

![Figure 6.1](images/notes-lec06-fig1.svg)

_Figure 6.1: The complex_ $`\omega`$ _plane. The integration runs along the real axis, on which the two singularities_ $`\omega = \pm \omega_{\vec{k}}`$ _lie (board at ▶ 1:18:25)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:18:25](images/notes-lec06-fig1.png)

</details>

To define the $`\omega`$ integral we use the standard trick of complex analysis: we go to the complex $`\omega`$ plane and **go around the singularities**. At each of the two singularities the contour can pass either above or below, so there are four different choices, and they give four possible solutions. Three of them are $`G_{R}`$, $`G_{A}`$ and $`G_{F}`$. The fourth is not frequently used and normally has no name; sometimes it is called $`\tilde{G}_{F}`$.

**The retarded function.** By its definition [(6.14)](#eq-6.14),

<a id="eq-6.38"></a>

```math
G_{R} \propto \theta ( t - t' ) , \qquad G_{R} = 0 \quad \text{for } t - t' < 0 . \qquad \text{(6.38)}
```

How do we achieve this by going around the poles? The exponential in [(6.36)](#eq-6.36) is

<a id="eq-6.39"></a>

```math
e^{i k \cdot ( x - x' )} = e^{- i \omega ( t - t' ) + i \vec{k} \cdot ( \vec{x} - \vec{x}' )} . \qquad \text{(6.39)}
```

Its $`\omega`$-dependent piece is $`e^{- i \omega ( t - t' )}`$. For $`t - t' < 0`$ the coefficient $`- i ( t - t' )`$ of $`\omega`$ is $`i`$ times a positive number, so for $`\omega`$ in the upper half plane the exponential decays, and we can do the integral by closing the contour in the upper half plane. For the result to be identically zero, the closed contour must not enclose any singularity. So for the retarded function the contour has to go **above** both singularities (Figure 6.2). Then there is no singularity inside the closed contour, and the integral is identically zero by Cauchy's theorem.

![Figure 6.2](images/notes-lec06-fig2.svg)

_Figure 6.2: The contour for_ $`G_{R}`$ _passes above both singularities; for_ $`t - t' < 0`$ _it is closed in the upper half plane and encloses nothing (board at ▶ 1:20:06)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:20:06](images/notes-lec06-fig2.png)

</details>

**The advanced function** is proportional to $`\theta ( t' - t )`$, so everything goes in the opposite direction: the contour passes **below** both singularities.

**The Feynman function.** Here the contour goes above one singularity and below the other: it passes **below** the one at $`\omega = - \omega_{\vec{k}}`$ and **above** the one at $`\omega = + \omega_{\vec{k}}`$ (Figure 6.3).

![Figure 6.3](images/notes-lec06-fig3.svg)

_Figure 6.3: The contours for_ $`G_{A}`$ _(top, below both singularities) and for_ $`G_{F}`$ _(bottom, below the left one and above the right one) (board at ▶ 1:21:02)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:21:02](images/notes-lec06-fig3.png)

</details>

> [!NOTE]
> **Note by Claude.** The lecture ends here, without a check of the choice for $`G_{F}`$. It can be checked with [(6.29)](#eq-6.29). For $`t > t'`$ the contour is closed in the lower half plane and encloses only $`\omega = + \omega_{\vec{k}}`$; the residue there turns [(6.36)](#eq-6.36) into $`\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} e^{- i \omega_{\vec{k}} ( t - t' ) + i \vec{k} \cdot ( \vec{x} - \vec{x}' )} = G_{+} ( x , x' )`$. For $`t < t'`$ it is closed in the upper half plane and encloses only $`\omega = - \omega_{\vec{k}}`$, which gives the same expression with $`e^{+ i \omega_{\vec{k}} ( t - t' )}`$, and that is $`G_{-} ( x , x' ) = G_{+} ( x' , x )`$. Together this is [(6.16)](#eq-6.16).

---

[← Lecture 5 Notes](08a-lecture-5-notes.md) · [Contents](00-contents.md) · [Lecture 6: transcript](09-lecture-6-propagators-and-green-functions.md) · [Lecture 7 Notes →](10a-lecture-7-notes.md)
