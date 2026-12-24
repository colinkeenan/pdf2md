<!-- pdf2md:added -->
[← Lecture 18 Notes](21a-lecture-18-notes.md) · [Contents](00-contents.md) · [Lecture 19: transcript](22-lecture-19-path-integrals-of-fermions.md) · [Lecture 20 Notes →](23a-lecture-20-notes.md)

---

# Lecture 19 Notes

<sup>Lecture 19 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=guQxqv6dhMU), the text between them is rewritten from the [transcript](22-lecture-19-path-integrals-of-fermions.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-19-apr-19-2023"></a>Lecture 19 (Apr. 19, 2023)

_Path integrals of fermions: integrals of Grassmann variables, real and complex Gaussian integrals, generating functions; the path integral of the Dirac field and its free propagator; perturbation theory with fermions; differences of the Feynman rules from the scalar case, for Green functions and for scattering amplitudes; an example in Yukawa theory._

<a id="s-19-1"></a>

## 19.1 Recap: Grassmann Variables

<sup>[▶ 0:10](https://www.youtube.com/watch?v=guQxqv6dhMU&t=10s)</sup>

At the end of the last lecture we introduced Grassmann variables, which anticommute already at the classical level. For two such variables $`\theta`$ and $`\eta`$,

<a id="eq-19.1"></a>

```math
\theta^{2} = 0 , \qquad \eta \theta = - \theta \eta , \qquad \eta^{2} = 0 . \qquad \text{(19.1)}
```

A function of $`\theta`$ is defined by its Taylor expansion, which has only two terms, a constant and a term proportional to $`\theta`$, because all higher powers vanish:

<a id="eq-19.2"></a>

```math
f ( \theta ) = f_{0} + f_{1} \theta . \qquad \text{(19.2)}
```

With several variables one likewise expands until the square of some variable would appear. Derivatives are always taken from the left,

<a id="eq-19.3"></a>

```math
\frac{d}{d \theta} f ( \theta ) = f_{1} , \qquad \text{(19.3)}
```

and integration is fixed by the two rules

<a id="eq-19.4"></a>

```math
\int d \theta \; 1 = 0 , \qquad \int d \theta \; \theta = 1 . \qquad \text{(19.4)}
```

From these two rules one can work out the integral of any function.

<a id="s-19-2"></a>

## 19.2 Grassmann Integrals

<sup>[▶ 2:18](https://www.youtube.com/watch?v=guQxqv6dhMU&t=138s)</sup>

**19.2.1 Two Variables**

A function of two variables is expanded as

<a id="eq-19.5"></a>

```math
f ( \theta_{1} , \theta_{2} ) = f_{0} + f_{1} \theta_{1} + f_{2} \theta_{2} + f_{12} \, \theta_{1} \theta_{2} . \qquad \text{(19.5)}
```

Its derivatives are defined in the same way; one only has to be a little careful about the direction from which they are taken. For the integral, keep in mind that the order of the measure matters, since $`\theta_{1}`$ and $`\theta_{2}`$ anticommute: $`d \theta_{1} d \theta_{2} = - d \theta_{2} d \theta_{1}`$. Inserting the expansion, the first three terms give zero by [(19.4)](#eq-19.4), and only the last term contributes:

<a id="eq-19.6"></a>

```math
\begin{aligned} \int d \theta_{1} d \theta_{2} \, f ( \theta_{1} , \theta_{2} ) &= f_{12} \int d \theta_{1} d \theta_{2} \; \theta_{1} \theta_{2} \\ &= - f_{12} \int d \theta_{1} \left( \int d \theta_{2} \; \theta_{2} \right) \theta_{1} = - f_{12} . \end{aligned} \qquad \text{(19.6)}
```

In the second line we exchanged $`\theta_{1}`$ and $`\theta_{2}`$, so that $`\theta_{2}`$ stands next to $`d \theta_{2}`$; the inner integral is $`1`$, and then the outer one is $`1`$ as well. The same is done with any number of variables. The rule to keep in mind is

<a id="eq-19.7"></a>

```math
\int d \theta_{1} d \theta_{2} \; \theta_{2} \theta_{1} = 1 : \qquad \text{(19.7)}
```

the inner integral is done first, then the outer one, with the variables in this nested order.

From the questions: the coefficients $`f_{0}`$, $`f_{1}`$, … are taken to be ordinary numbers; they can be complex.

**19.2.2 Gaussian Integrals**

<sup>[▶ 5:20](https://www.youtube.com/watch?v=guQxqv6dhMU&t=320s)</sup>

A Gaussian integral looks complicated but is simple, because only a single term of the expansion survives: the next term of the Taylor series would contain $`\theta_{1}^{2}`$ or $`\theta_{2}^{2}`$. So

<a id="eq-19.8"></a>

```math
\int d \theta_{1} d \theta_{2} \; e^{- \theta_{1} a_{12} \theta_{2}} = \int d \theta_{1} d \theta_{2} \, ( 1 - \theta_{1} a_{12} \theta_{2} ) = a_{12} . \qquad \text{(19.8)}
```

This generalizes to an arbitrary even number of variables, with $`i`$ and $`j`$ summed:

<a id="eq-19.9"></a>

```math
\int d \theta_{1} \cdots d \theta_{2 n} \; e^{- \frac{1}{2} \theta_{i} a_{i j} \theta_{j}} = \sqrt{\det a} , \qquad i , j = 1 , \ldots , 2 n , \qquad a_{i j} \ \text{antisymmetric} . \qquad \text{(19.9)}
```

The strategy is again to expand and work term by term; at some order a $`\theta`$ repeats and the expansion truncates. But one can see the answer without calculation. If the expansion does not go far enough, the integral gives zero, because there must be one $`\theta`$ for each $`d \theta`$. So the only contributing term is the one in which each $`\theta`$ appears exactly once, and working it out gives $`\sqrt{\det a}`$. The matrix $`a_{i j}`$ is antisymmetric by definition, since $`\theta_{i}`$ and $`\theta_{j}`$ anticommute.

Compare the ordinary Gaussian integral with the same quadratic form. If the $`\theta`$ were ordinary variables, one would get a constant (a power of $`2 \pi`$) divided by $`\sqrt{\det a}`$. For Grassmann variables the result is proportional to the determinant, not divided by it.

<a id="s-19-3"></a>

## 19.3 Complex Grassmann Variables

<sup>[▶ 9:34](https://www.youtube.com/watch?v=guQxqv6dhMU&t=574s)</sup>

From two real Grassmann variables $`\theta_{1}`$, $`\theta_{2}`$ (and the ordinary $`i`$) we form

<a id="eq-19.10"></a>

```math
\theta = \frac{1}{\sqrt{2}} ( \theta_{1} + i \theta_{2} ) , \qquad \theta^{*} = \frac{1}{\sqrt{2}} ( \theta_{1} - i \theta_{2} ) . \qquad \text{(19.10)}
```

The complex conjugate of a product is defined as

<a id="eq-19.11"></a>

```math
( \theta \eta )^{*} = \eta^{*} \theta^{*} . \qquad \text{(19.11)}
```

This differs from ordinary variables: for Grassmann variables, complex conjugation reverses the order, as the Hermitian conjugate of operators does. A function of a complex Grassmann variable is expanded in $`\theta`$ and $`\theta^{*}`$,

<a id="eq-19.12"></a>

```math
f ( \theta , \theta^{*} ) = c_{0} + c_{1} \theta + \bar{c}_{1} \theta^{*} + c_{11} \, \theta \theta^{*} , \qquad \text{(19.12)}
```

and the expansion stops there, because further terms would contain $`\theta^{2}`$ or $`\theta^{* 2}`$. For the integration we choose the convention

<a id="eq-19.13"></a>

```math
\int d \theta \, d \theta^{*} \; \theta^{*} \theta \equiv 1 , \qquad \text{(19.13)}
```

which corresponds to a specific choice of the measure $`d \theta \, d \theta^{*}`$.

From the questions: in these integrals $`\theta`$ and $`\theta^{*}`$ can be viewed as independent variables, since they are built from the two independent variables $`\theta_{1}`$ and $`\theta_{2}`$.

**19.3.1 Complex Gaussian Integrals**

<sup>[▶ 12:00](https://www.youtube.com/watch?v=guQxqv6dhMU&t=720s)</sup>

For a single complex variable, with $`b`$ an arbitrary number, expanding in a power series as before gives

<a id="eq-19.14"></a>

```math
\int d \theta^{*} d \theta \; e^{- \theta^{*} b \theta} = b . \qquad \text{(19.14)}
```

For several variables, with $`i`$ and $`j`$ summed,

<a id="eq-19.15"></a>

```math
\int \prod_{j = 1}^{n} ( d \theta_{j}^{*} d \theta_{j} ) \; e^{- \theta_{i}^{*} A_{i j} \theta_{j}} = \det A . \qquad \text{(19.15)}
```

Again only one term of the expansion contributes, the one in which each $`\theta_{j}`$ and each $`\theta_{j}^{*}`$ appears exactly once, and it gives precisely $`\det A`$. This should be contrasted with the ordinary Gaussian integral over complex variables, which gives a constant over $`\det A`$. That Grassmann variables give $`\det A`$ instead is a key feature in distinguishing fermions from bosons, and it plays a very important role.

**19.3.2 Gaussian Integrals with Sources**

<sup>[▶ 14:12](https://www.youtube.com/watch?v=guQxqv6dhMU&t=852s)</sup>

We will meet more general Gaussian integrals. Collect the variables into columns,

<a id="eq-19.16"></a>

```math
\theta = \begin{pmatrix} \theta_{1} \\ \vdots \\ \theta_{n} \end{pmatrix} , \qquad \eta = \begin{pmatrix} \eta_{1} \\ \vdots \\ \eta_{n} \end{pmatrix} , \qquad \text{(19.16)}
```

where the $`\eta_{j}`$ are other Grassmann variables, and let the dagger mean transpose and complex conjugate. With linear terms added to the quadratic one, completing the square (in its Grassmann version) gives

<a id="eq-19.17"></a>

```math
\begin{aligned} \int \prod_{j = 1}^{n} ( d \theta_{j}^{*} d \theta_{j} ) \, \exp \left( - \theta^{\dagger} A \theta + \eta^{\dagger} \theta + \theta^{\dagger} \eta \right) &= \det A \, \exp \left( \eta^{\dagger} A^{- 1} \eta \right) \\ &\equiv I ( \eta , \eta^{*} ) . \end{aligned} \qquad \text{(19.17)}
```

Up to signs and factors of $`i`$, this is exactly what one expects after completing the square: $`A^{- 1}`$ appears between the $`\eta`$'s.

From the questions:

- $`A`$ here does not have to be antisymmetric; it can be a general complex matrix.
- $`I ( \eta , \eta^{*} )`$ is just a short name for the integral. It is a generating function: any product of the $`\theta_{k}`$ and $`\theta_{l}^{*}`$ in the integrand can be obtained by taking derivatives of $`I`$.

**19.3.3 The Two-Point Function**

<sup>[▶ 17:06](https://www.youtube.com/watch?v=guQxqv6dhMU&t=1026s)</sup>

One last formula, and then we can turn to the Dirac field. Let $`I ( 0 , 0 )`$ be the integral [(19.17)](#eq-19.17) with $`\eta = \eta^{*} = 0`$, and consider the integral with $`\theta_{k}`$ and $`\theta_{l}^{*}`$ inserted. It is obtained from $`I`$ by two derivatives, which bring down $`\theta_{k}`$ and $`\theta_{l}^{*}`$ (one has to get the sign right), after which the sources are set to zero:

<a id="eq-19.18"></a>

```math
\begin{aligned} \frac{1}{I ( 0 , 0 )} \int \prod_{j = 1}^{n} ( d \theta_{j}^{*} d \theta_{j} ) \; \theta_{k} \theta_{l}^{*} \, e^{- \theta^{\dagger} A \theta} &= \frac{1}{I} \left( - \frac{\partial}{\partial \eta_{k}^{*}} \right) \left( \frac{\partial}{\partial \eta_{l}} \right) I ( \eta , \eta^{*} ) \Big|_{\eta = \eta^{*} = 0} \\ &= ( A^{- 1} )_{k l} . \end{aligned} \qquad \text{(19.18)}
```

This is the same as in the bosonic case: a Gaussian integral with two variables inserted gives the inverse of the matrix, up to a constant.

<a id="s-19-4"></a>

## 19.4 Path Integral for the Dirac Field

<sup>[▶ 21:06](https://www.youtube.com/watch?v=guQxqv6dhMU&t=1266s)</sup>

The Dirac field is a spinor field with four components, each depending on the spacetime coordinates:

<a id="eq-19.19"></a>

```math
\psi ( x ) = \begin{pmatrix} \psi_{1} ( x ) \\ \vdots \\ \psi_{4} ( x ) \end{pmatrix} . \qquad \text{(19.19)}
```

Normally we would take the components to be ordinary functions. To capture the fermionic nature of the Dirac field correctly, we now require that **$`\psi_{\alpha} ( x )`$, $`\alpha = 1 , \ldots , 4`$, take values in the Grassmann numbers.** The coordinate $`x`$ is still an ordinary spacetime point; for each $`x`$, $`\psi_{\alpha} ( x )`$ is a Grassmann number, so $`\psi_{\alpha}`$ is a function from ordinary spacetime to the space of Grassmann numbers. In particular,

<a id="eq-19.20"></a>

```math
\psi_{\alpha} ( x ) \, \psi_{\beta} ( y ) = - \psi_{\beta} ( y ) \, \psi_{\alpha} ( x ) . \qquad \text{(19.20)}
```

That is the only difference. Otherwise everything is exactly the same as what we did before for the scalar field; only the variables we integrate over are now Grassmann variables. With $`| \Omega \rangle`$ the vacuum and $`X`$ a product of operators, the time-ordered correlation functions are

<a id="eq-19.21"></a>

```math
\frac{\langle \Omega | T X | \Omega \rangle}{\langle \Omega | \Omega \rangle} = \frac{\int D \bar{\psi} D \psi \; X \, e^{i S [ \psi , \bar{\psi} ]}}{\int D \bar{\psi} D \psi \; e^{i S [ \psi , \bar{\psi} ]}} , \qquad \text{(19.21)}
```

where $`S`$ is whatever the action is. The notation $`D \psi`$ means the product over all components,

<a id="eq-19.22"></a>

```math
D \psi = \prod_{\alpha = 1}^{4} D \psi_{\alpha} ( t , \vec{x} ) , \qquad \text{(19.22)}
```

and each $`D \psi_{\alpha} ( t , \vec{x} )`$ is defined exactly as for a bosonic field, except that the variables are Grassmann. $`X`$ is now a product of $`\psi`$'s, and everything we did before carries over.

To calculate, for example, the propagator, it is convenient to introduce a generating functional, as we did for the Gaussian integral [(19.17)](#eq-19.17):

<a id="eq-19.23"></a>

```math
Z [ \eta , \bar{\eta} ] \equiv \int D \bar{\psi} D \psi \; e^{i S + \int d^{4} x \, ( \bar{\eta} \psi + \bar{\psi} \eta )} . \qquad \text{(19.23)}
```

Derivatives with respect to the sources bring down powers of $`\psi`$ and $`\bar{\psi}`$; if we know $`Z`$, we can calculate any $`X`$.

From the questions:

- Nothing new needs to be derived here: [(19.21)](#eq-19.21) can be viewed as the definition, carried over from the scalar case with all variables replaced by Grassmann variables.
- $`\bar{\eta}`$ can be treated simply as a variable independent of $`\eta`$; one need not think of a $`\gamma^{0}`$ in it.
- $`\eta`$ is Grassmann, and it depends on spacetime, since we want to take derivatives that give $`\psi ( x )`$. Like $`\psi`$ it has four components, $`\eta_{1} ( x ) , \ldots , \eta_{4} ( x )`$; the same holds for $`\bar{\eta}`$.
- A Grassmann integral is not always a complex number. Without sources the result here is a c-number; with the sources $`\eta`$ present it is a function of the Grassmann variables $`\eta`$.

<a id="s-19-5"></a>

## 19.5 The Free Dirac Theory

<sup>[▶ 28:12](https://www.youtube.com/watch?v=guQxqv6dhMU&t=1692s)</sup>

So far everything is completely general: $`S`$ can be anything. For the Dirac theory the action is

<a id="eq-19.24"></a>

```math
S_{0} = - i \int d^{4} x \; \bar{\psi} \left( \gamma^{\mu} \partial_{\mu} - m \right) \psi . \qquad \text{(19.24)}
```

It is quadratic in $`\psi`$, so the path integral is a Gaussian integral. As before, we first write the action in the form of a matrix:

<a id="eq-19.25"></a>

```math
S_{0} = i \int d^{4} x \, d^{4} y \; \bar{\psi}_{\alpha} ( x ) \, A_{\alpha \beta} ( x - y ) \, \psi_{\beta} ( y ) , \qquad A_{\alpha \beta} ( x - y ) = - \delta^{( 4 )} ( x - y ) \left( {\partial\!\!\!/}_{y} - m \right)_{\alpha \beta} . \qquad \text{(19.25)}
```

Here $`A_{\alpha \beta} ( x - y )`$ is a matrix both in spinor space and in the space of functions, and the subscript $`y`$ says that the derivative acts on $`y`$.

> [!NOTE]
> **Note by Claude.** The board has $`- i \int d^{4} x \, d^{4} y \; \bar{\psi}_{\alpha} ( x ) A_{\alpha \beta} ( x - y ) \psi_{\beta} ( y )`$, with the $`A`$ of [(19.25)](#eq-19.25); the lecturer says "$`i`$". With the minus sign in $`A`$, only $`+ i`$ gives back [(19.24)](#eq-19.24). It is also what the following lines need: then $`i S_{0} = - \int \bar{\psi} A \psi`$ has the form $`- \theta^{\dagger} A \theta`$ of [(19.17)](#eq-19.17), and in momentum space ($`\psi \propto e^{i k \cdot y}`$, $`{\partial\!\!\!/}_{y} \to i {k\!\!\!/}`$) $`A = - i {k\!\!\!/} + m`$, whose inverse is the Feynman propagator $`D_{F} ( k ) = 1 / ( - i {k\!\!\!/} + m - i \epsilon )`$ of [Lecture 16](19a-lecture-16-notes.md), equation (16.32).

Now the path integral has the Gaussian form, and we generalize [(19.17)](#eq-19.17): the generating functional of the free Dirac theory is

<a id="eq-19.26"></a>

```math
Z^{( 0 )} [ \eta , \bar{\eta} ] = \det A \, \exp \left[ \bar{\eta} \cdot D^{( 0 )} \cdot \eta \right] , \qquad \text{(19.26)}
```

where the determinant is to be understood both in spinor space and in the space of functions, and the exponent is shorthand for

<a id="eq-19.27"></a>

```math
\bar{\eta} \cdot D^{( 0 )} \cdot \eta = \int d^{4} x \, d^{4} y \; \bar{\eta}_{\alpha} ( x ) \, D_{\alpha \beta}^{( 0 )} ( x - y ) \, \eta_{\beta} ( y ) . \qquad \text{(19.27)}
```

$`D^{( 0 )}`$ is the inverse of the matrix $`A`$:

<a id="eq-19.28"></a>

```math
D_{\alpha \beta}^{( 0 )} ( x - y ) = ( A^{- 1} )_{\alpha \beta} ( x - y ) . \qquad \text{(19.28)}
```

By the same argument as in the bosonic case, one can show that this is **the Feynman propagator of $`\psi`$**, the time-ordered propagator.

**19.5.1 Correlation Functions**

<sup>[▶ 36:02](https://www.youtube.com/watch?v=guQxqv6dhMU&t=2162s)</sup>

From [(19.26)](#eq-19.26) we can find all correlation functions of the free theory by taking derivatives. With our previous convention, $`| 0 \rangle`$ denotes the vacuum of the free theory and $`| \Omega \rangle`$ that of an interacting theory. Up to a sign,

<a id="eq-19.29"></a>

```math
\begin{aligned} \langle 0 | T \, \psi ( x_{1} ) \cdots \bar{\psi} ( x_{n} ) | 0 \rangle &= \frac{1}{Z^{( 0 )} [ 0 , 0 ]} \frac{\delta}{\delta \bar{\eta} ( x_{1} )} \cdots \frac{\delta}{\delta \eta ( x_{n} )} Z^{( 0 )} [ \eta , \bar{\eta} ] \Big|_{\eta = \bar{\eta} = 0} \\ &= \sum \text{all contractions} . \end{aligned} \qquad \text{(19.29)}
```

For each $`\psi`$ we take a derivative with respect to $`\bar{\eta}`$, for each $`\bar{\psi}`$ one with respect to $`\eta`$. Because in the exponent of [(19.26)](#eq-19.26) $`\bar{\eta}`$ is always paired with $`\eta`$ through $`D^{( 0 )}`$, the result is the sum of all possible contractions, and each contraction is a propagator:

<a id="eq-19.30"></a>

```math
\psi_{\alpha} ( x_{1} ) \, \bar{\psi}_{\beta} ( x_{2} ) \ \text{contracted} = D_{\alpha \beta}^{( 0 )} ( x_{1} - x_{2} ) . \qquad \text{(19.30)}
```

From here on we often suppress the spinor indices.

One thing needs care: everything now anticommutes, so when we take the derivatives, or contract, we must watch the order of the $`\psi`$'s. For example, in

<a id="eq-19.31"></a>

```math
\langle 0 | T \, \psi ( x_{1} ) \, \bar{\psi} ( x_{2} ) \, \bar{\psi} ( x_{3} ) \, \psi ( x_{4} ) | 0 \rangle = - D^{( 0 )} ( x_{1} - x_{2} ) \, D^{( 0 )} ( x_{4} - x_{3} ) + D^{( 0 )} ( x_{1} - x_{3} ) \, D^{( 0 )} ( x_{4} - x_{2} ) \qquad \text{(19.31)}
```

there are two possible contractions: $`x_{1}`$ with $`x_{2}`$ and $`x_{3}`$ with $`x_{4}`$, or $`x_{1}`$ with $`x_{3}`$ and $`x_{2}`$ with $`x_{4}`$. In the first, $`\bar{\psi} ( x_{3} )`$ and $`\psi ( x_{4} )`$ must be exchanged to bring them into the order $`\psi \bar{\psi}`$, which gives the minus sign. In the second, $`\bar{\psi} ( x_{2} )`$ is moved two positions to the right, past $`\psi ( x_{4} )`$; then $`\psi ( x_{1} )`$ and $`\bar{\psi} ( x_{3} )`$, and $`\psi ( x_{4} )`$ and $`\bar{\psi} ( x_{2} )`$, are neighbours, and the sign is positive. Apart from such signs, everything is the same as before.

<a id="s-19-6"></a>

## 19.6 The Interacting Theory

<sup>[▶ 41:35](https://www.youtube.com/watch?v=guQxqv6dhMU&t=2495s)</sup>

In the interacting theory we do perturbation theory exactly as before, writing the correlation functions in terms of those of the free theory, with $`S_{I}`$ the interaction part of the action:

<a id="eq-19.32"></a>

```math
\frac{\langle \Omega | T X | \Omega \rangle}{\langle \Omega | \Omega \rangle} = \frac{\langle 0 | T \, X \, e^{i S_{I}} | 0 \rangle}{\langle 0 | T \, e^{i S_{I}} | 0 \rangle} . \qquad \text{(19.32)}
```

Everything is the same, except that the integrals are over Grassmann variables. Again one can show that **diagrams with vacuum bubbles cancel**, so they need not be included, and the $`\epsilon`$ prescription is

<a id="eq-19.33"></a>

```math
m \to m - i \epsilon . \qquad \text{(19.33)}
```

So the formalism developed for interacting scalar fields applies here identically, except that we have to be careful about signs, which come from exchanging fermions. Apart from these subtleties of signs everything is the same; but the signs can sometimes be annoying.

<a id="s-19-7"></a>

## 19.7 Feynman Rules with Fermions

<sup>[▶ 44:17](https://www.youtube.com/watch?v=guQxqv6dhMU&t=2657s)</sup>

We can draw Feynman diagrams and write down Feynman rules as before. Here we emphasize the **differences of the Feynman rules from the scalar case**. Recall that there are rules for Green functions and rules for scattering amplitudes: in a scattering amplitude the external legs are truncated, in a Green function they are not.

**19.7.1 Green Functions**

<sup>[▶ 46:03](https://www.youtube.com/watch?v=guQxqv6dhMU&t=2763s)</sup>

(a) **Propagator.** The propagator is again represented by a line. Since we have a complex field, as for the complex scalar field we assign an arrow to the line, which indicates the direction of the flow of charge. We always let the arrow flow **from the barred side to the unbarred side**. For the contraction [(19.30)](#eq-19.30) of $`\psi_{\alpha} ( x_{1} )`$ with $`\bar{\psi}_{\beta} ( x_{2} )`$, the arrow goes from $`\beta , x_{2}`$ to $`\alpha , x_{1}`$, and in coordinate space the line gives $`D_{\alpha \beta}^{( 0 )} ( x_{1} - x_{2} )`$. This is a charge arrow, not a momentum arrow.

In momentum space we do not label the locations, only the indices $`\alpha`$ and $`\beta`$, and we additionally assign a momentum. Its direction can be chosen at will; often, for convenience and as in the scalar case, we choose it along the charge arrow, and where we want it different we draw a separate momentum arrow. With momentum $`k`$ along the arrow, the propagator is what we found before,

<a id="eq-19.34"></a>

```math
- \left( \frac{1}{i {k\!\!\!/} - m + i \epsilon} \right)_{\alpha \beta} . \qquad \text{(19.34)}
```

The charge arrow is not arbitrary; the momentum arrow is.

(b) **External points.** For a correlation function, some of the external points are $`\psi`$'s and some are $`\bar{\psi}`$'s. By the same rule, the arrow leaves an external point $`\bar{\psi}_{\alpha} ( x )`$ and comes into an external point $`\psi_{\alpha} ( x )`$. In momentum space, with the momentum $`k`$ chosen along the arrow, the lines are drawn in the same way.

(c) **Spinor indices are contracted following the arrows.** Now there are spinors: the propagator is a matrix and each spinor is a vector, so we must be careful about the indices. The statement is a bit heuristic here; its meaning is explained in detail below, for the scattering amplitudes.

![Figure 19.1](images/notes-lec19-fig1.svg)

_Figure 19.1: The rules for Green functions on the board: the propagator in coordinate and in momentum space, and the arrows at external points $`\bar{\psi}_{\alpha} ( x )`$ and $`\psi_{\alpha} ( x )`$ (board at ▶ 54:10)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 54:10](images/notes-lec19-fig1.png)

</details>

From the questions:

- The propagator can be read as a particle propagating in one direction or as the antiparticle propagating in the opposite direction; either interpretation works, as for the complex scalar. What matters is the direction of the charge flow.
- For correlation functions one only looks at the external points; particles enter when we talk about scattering amplitudes.

**19.7.2 Scattering Amplitudes**

<sup>[▶ 53:46](https://www.youtube.com/watch?v=guQxqv6dhMU&t=3226s)</sup>

The rules for scattering amplitudes follow again from the LSZ (Lehmann–Symanzik–Zimmermann) reduction formula, which we will not derive. Some initial particles scatter into some final particles, and now we specify each particle not only by its momentum but also by its polarization: $`p_{1}`$ is the momentum of an incoming particle and $`r_{1}`$ its polarization, and so on; for an antiparticle we put a bar on the polarization label, as in $`\bar{r}_{2}`$. The same is done for the final state. We want to calculate

<a id="eq-19.35"></a>

```math
\langle k_{1} s_{1} , k_{2} \bar{s}_{2} , \ldots | p_{1} r_{1} , p_{2} \bar{r}_{2} , \ldots \rangle , \qquad \text{(19.35)}
```

specified by the initial and final momenta and polarizations, with a bar for antiparticles.

Between the scattering amplitude and the Green function the only difference is in the external lines; all the internal propagators are the same. In the scalar case we simply removed the external lines. Here we must be more careful, because the particles have polarizations, and it is reasonable to expect that the polarization of each particle is specified by the functions $`u`$ and $`v`$ derived earlier. So we truncate the propagators of all the external lines, but **we need to assign polarization vectors for each initial and final particle**, particle or antiparticle. With the momentum always drawn along the charge arrow, the rules are:

- initial state, particle $`r_{1}`$ of momentum $`p_{1}`$: the arrow points into the diagram; factor $`u_{r_{1}} ( p_{1} )`$;
- initial state, antiparticle $`\bar{r}_{2}`$ of momentum $`p_{2}`$: the arrow is reversed and points out of the diagram; factor $`\bar{v}_{r_{2}} ( p_{2} )`$;
- final state, particle $`s_{1}`$ of momentum $`k_{1}`$: the arrow points out of the diagram; factor $`\bar{u}_{s_{1}} ( k_{1} )`$;
- final state, antiparticle $`\bar{s}_{2}`$ of momentum $`k_{2}`$: the arrow points into the diagram; factor $`v_{s_{2}} ( k_{2} )`$.

In a scattering amplitude we forget the external propagators and attach to each external line its polarization vector, according to these rules.

![Figure 19.2](images/notes-lec19-fig2.svg)

_Figure 19.2: The polarization vectors of the external lines, for the initial and the final state (board at ▶ 1:01:40)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:01:40](images/notes-lec19-fig2.png)

</details>

**Why these rules.** Recall the structure of the Dirac field and its conjugate,

<a id="eq-19.36"></a>

```math
\psi = a \, u + b^{\dagger} v , \qquad \bar{\psi} = a^{\dagger} \bar{u} + b \, \bar{v} . \qquad \text{(19.36)}
```

Take the initial state with one particle. Ignoring the factors of proportionality, it is created by $`a^{\dagger}`$, and to get $`a^{\dagger}`$ we need $`\bar{\psi}`$. Since $`\bar{\psi}`$ contains other things as well, we multiply it by the polarization vector, which extracts the $`a_{\vec{p}_{1}}^{( r_{1} ) \dagger}`$ piece (one can verify this; heuristically it is clear):

<a id="eq-19.37"></a>

```math
| p_{1} , r_{1} \rangle \propto \left( a_{\vec{p}_{1}}^{( r_{1} )} \right)^{\dagger} | 0 \rangle \propto \int d^{3} \vec{x} \; e^{i p_{1} \cdot x} \, \bar{\psi} ( x ) \, \gamma^{0} \, u_{r_{1}} ( \vec{p}_{1} ) \, | 0 \rangle . \qquad \text{(19.37)}
```

This is the polarization vector $`u_{r_{1}} ( p_{1} )`$ to be included for this line. The arrow goes out of the external point because the state is made with $`\bar{\psi}`$, and by our rule the arrow always comes out of $`\bar{\psi}`$. The other rules are understood in the same way. For example, the initial antiparticle is created by $`\psi`$, and to extract its $`b^{\dagger}`$ term we multiply by $`\bar{v}`$, which is contracted with the $`v`$ in $`\psi`$.

> [!NOTE]
> **Note by Claude.** The board has $`e^{- i p_{1} \cdot x}`$ in [(19.37)](#eq-19.37), and "$`=`$" before the integral. In this course $`\psi`$ contains $`a_{\vec{k}}^{( s )} u_{s} \, e^{i k \cdot x}`$ ([Lecture 16](19a-lecture-16-notes.md), equation (16.5)), so $`\bar{\psi}`$ contains $`a_{\vec{k}}^{( s ) \dagger} \bar{u}_{s} \, e^{- i k \cdot x}`$, and the integral over $`\vec{x}`$ picks out $`\vec{k} = \vec{p}_{1}`$ only with $`e^{+ i p_{1} \cdot x}`$. The relation holds only up to a factor (from $`\bar{u}_{s} \gamma^{0} u_{r} = - u_{s}^{\dagger} u_{r}`$ and the normalization of the modes), hence the "$`\propto`$", as in the first step and in the lecturer's "don't worry about the proportional factor".

From the questions:

- The polarization is there because the particle has spin; it characterizes the polarization of the spin, and it is always present for fermions. For a scalar all these factors are just $`1`$, since there is no polarization.
- In real experiments it is often not easy to observe the polarization; in general one observes unpolarized particles.

**19.7.3 The Rule for Spinor Indices**

<sup>[▶ 1:05:09](https://www.youtube.com/watch?v=guQxqv6dhMU&t=3909s)</sup>

We can now state the rule (c) for the spinor indices more precisely, for scattering amplitudes:

- **The spinor indices are contracted by starting at one end of a fermionic line, with the external factor either $`\bar{u}`$ or $`\bar{v}`$, and going along the complete line following the arrow backwards.**

Each amplitude must in the end give a number, but all the factors are spinors (or matrices in spinor space), so all the spinor indices must be contracted with each other. That is why we always start with $`\bar{u}`$ or $`\bar{v}`$: these are row vectors, and in the end they are contracted with column vectors. By the rules above, $`\bar{u}`$ belongs to a final particle and $`\bar{v}`$ to an initial antiparticle; in both cases the arrow points toward the external point, so starting there we have to go along the line backwards. The rule is a little abstract; an example makes it clear.

<a id="s-19-8"></a>

## 19.8 Example: Yukawa Theory

<sup>[▶ 1:07:42](https://www.youtube.com/watch?v=guQxqv6dhMU&t=4062s)</sup>

A very important example in the development of particle physics is the theory Yukawa proposed in the 1930s, for which he received a Nobel Prize. Take the Klein–Gordon Lagrangian density for a scalar field $`\phi`$ and the Dirac Lagrangian for $`\psi`$, and let them interact through a term $`- g \phi \bar{\psi} \psi`$:

<a id="eq-19.38"></a>

```math
\mathcal{L} = \mathcal{L}_{\mathrm{KG}} [ \phi ] + \mathcal{L}_{\mathrm{Dirac}} [ \psi ] - g \phi \bar{\psi} \psi . \qquad \text{(19.38)}
```

This is clearly Lorentz invariant. The Feynman rules in momentum space are: a dashed line for $`\phi`$ and a solid line with an arrow for $`\psi`$, with momentum $`k`$,

<a id="eq-19.39"></a>

```math
\phi : \ \frac{- i}{k^{2} + m^{2} - i \epsilon} , \qquad \psi : \ - \frac{1}{i {k\!\!\!/} - m + i \epsilon} , \qquad \text{(19.39)}
```

and a vertex where the dashed line meets one fermion line coming in and one going out (the interaction has one $`\psi`$ and one $`\bar{\psi}`$), with the factor

<a id="eq-19.40"></a>

```math
- i g . \qquad \text{(19.40)}
```

In principle the two fields can have different masses; below, the mass of $`\phi`$ is called $`\tilde{m}`$.

When Yukawa considered this theory, $`\psi`$ corresponded to the proton and $`\phi`$ to the pion, and he used it to explain the nuclear force between protons. One can also think of $`\psi`$ as, say, the electron and of $`\phi`$ as the Higgs field.

**The process P + P → P + P.** Denote a $`\psi`$ particle by P and consider two particles scattering into two particles,

<a id="eq-19.41"></a>

```math
\mathrm{P} + \mathrm{P} \to \mathrm{P} + \mathrm{P} . \qquad \text{(19.41)}
```

The incoming lines must have their arrows going in, the outgoing ones going out. Label the incoming particles $`p_{1} , s_{1}`$ and $`p_{2} , s_{2}`$ and the outgoing ones $`p_{1}' , s_{1}'`$ and $`p_{2}' , s_{2}'`$. At lowest order there are two diagrams: in the first, the line from $`p_{1}`$ goes to $`p_{1}'`$ and the line from $`p_{2}`$ to $`p_{2}'`$, with a $`\phi`$ exchanged between them; in the second the outgoing lines are interchanged, so that $`p_{1}`$ goes to $`p_{2}'`$ and $`p_{2}`$ to $`p_{1}'`$.

![Figure 19.3](images/notes-lec19-fig3.svg)

_Figure 19.3: The two lowest-order diagrams of P + P → P + P in Yukawa theory, with the polarization vectors $`u`$, $`\bar{u}`$ of the external lines and the momenta $`p_{1}' - p_{1}`$ and $`p_{2}' - p_{1}`$ of the exchanged $`\phi`$ (board at ▶ 1:19:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:19:00](images/notes-lec19-fig3.png)

</details>

Each diagram has two fermionic lines. Following the rule, each line starts at its outgoing particle, with $`\bar{u}_{s_{1}'}`$ or $`\bar{u}_{s_{2}'}`$, and goes backwards along the arrow to an incoming particle, with $`u_{s_{1}}`$ or $`u_{s_{2}}`$. Since the vertex here is just a number, each line gives a number $`\bar{u} \, u`$. With $`( - i g )^{2}`$ for the two vertices and the $`\phi`$ propagator, the amplitude is

<a id="eq-19.42"></a>

```math
\begin{aligned} & ( - i g )^{2} \; \bar{u}_{s_{1}'} ( p_{1}' ) \, u_{s_{1}} ( p_{1} ) \, \frac{- i}{( p_{1}' - p_{1} )^{2} + \tilde{m}^{2} - i \epsilon} \, \bar{u}_{s_{2}'} ( p_{2}' ) \, u_{s_{2}} ( p_{2} ) \\ & - ( - i g )^{2} \; \bar{u}_{s_{1}'} ( p_{1}' ) \, u_{s_{2}} ( p_{2} ) \, \frac{- i}{( p_{2}' - p_{1} )^{2} + \tilde{m}^{2} - i \epsilon} \, \bar{u}_{s_{2}'} ( p_{2}' ) \, u_{s_{1}} ( p_{1} ) . \end{aligned} \qquad \text{(19.42)}
```

In the second diagram $`\bar{u}_{s_{1}'} ( p_{1}' )`$ is connected with $`u_{s_{2}} ( p_{2} )`$ into one line, and $`\bar{u}_{s_{2}'} ( p_{2}' )`$ with $`u_{s_{1}} ( p_{1} )`$; the momentum of the exchanged $`\phi`$ works out to be $`p_{2}' - p_{1}`$. The final point is **the relative minus sign** between the two terms. The two diagrams differ by the exchange of the order of two external legs, and exchanging two fermions gives a minus sign.

> [!NOTE]
> **Note by Claude.** In the first term the board has $`\bar{u}_{s_{1}'} ( p_{1} )`$; the text writes $`p_{1}'`$, as the lecturer says and as the outgoing particle requires (the second term on the board has $`p_{1}'`$). The mass in the denominators is written $`\tilde{m}`$, as the lecturer says ("here is m tilde"); on the board the tilde is hard to make out.

So one simply starts each fermionic line with $`\bar{u}`$ or $`\bar{v}`$, follows the arrow backwards, and keeps track of all the gamma matrices and spinor indices; in the end one multiplies with a column vector and gets a number. This example is simple: the vertex is just a number, and there is no fermion propagator, only a bosonic one. Later we will meet vertices that contain matrices, which is a little more complicated.

From the questions:

- Momentum conservation is always assumed at the vertices, though we do not write it explicitly; in the second diagram the momentum of the $`\phi`$ line is $`p_{2}' - p_{1}`$.
- Which of the two terms carries the minus sign does not matter: an overall sign does not matter, because to get a probability (a cross section) the amplitude is squared. We do not normally keep track of overall signs, only of relative signs.
- In this example the Grassmann nature of the fields shows up only in the relative minus sign between the two diagrams; the spinor nature is reflected in having to keep track of the spinor indices. Without the exchange of the two fermions one misses this minus sign. With operators one could get the sign as well, but one has to know that they must be exchanged.
- When Yukawa proposed the theory he did not know all these details. To explain the nuclear force between protons and neutrons, he postulated that they exchange a scalar particle, and from the strength of the nuclear interaction he estimated its mass. Such a particle was then found: the pion. That is how the pion was first discovered.

---

[← Lecture 18 Notes](21a-lecture-18-notes.md) · [Contents](00-contents.md) · [Lecture 19: transcript](22-lecture-19-path-integrals-of-fermions.md) · [Lecture 20 Notes →](23a-lecture-20-notes.md)
